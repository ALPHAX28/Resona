package com.resona.music.player

import android.content.ComponentName
import android.content.Context
import android.net.Uri
import androidx.core.content.ContextCompat
import androidx.media3.common.MediaItem
import androidx.media3.common.MediaMetadata
import androidx.media3.common.PlaybackException
import androidx.media3.common.Player
import androidx.media3.session.MediaController
import androidx.media3.session.SessionToken
import com.resona.music.data.InnerTubeClient
import com.resona.music.data.LocalLibraryRepository
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.AudioQualityPref
import com.resona.music.model.PlaybackUiState
import com.resona.music.model.RepeatMode
import com.resona.music.model.ResolvedStreamInfo
import com.resona.music.model.StreamLoadStatus
import com.resona.music.model.TrackItem
import com.resona.music.model.isSafeHttpsUrl
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import java.util.concurrent.ConcurrentHashMap

class PlaybackController(
    private val context: Context,
    private val api: InnerTubeClient,
    private val repo: LocalLibraryRepository,
    private val network: NetworkMonitor,
    private val onRequestMoreRecommendations: (TrackItem, Boolean) -> Unit,
    private val onLyricsLoadingChanged: (Boolean) -> Unit = {},
    private val onLyricsLoaded: (String, com.resona.music.model.LyricsData?) -> Unit,
) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private var controller: MediaController? = null

    private val _state = MutableStateFlow(PlaybackUiState())
    val state: StateFlow<PlaybackUiState> = _state.asStateFlow()

    private val streamCache = ConcurrentHashMap<String, ResolvedStreamInfo>()
    private val failedClientsByVideo = ConcurrentHashMap<String, MutableSet<String>>()
    private var resolveJob: Job? = null
    private var retryJob: Job? = null
    private var sleepTimerJob: Job? = null
    private var trackPlayStartMs: Long = 0L
    private var trackRecordedRecentId: String? = null
    private var playEpoch: Long = 0L

    private val listener = object : Player.Listener {
        override fun onPlaybackStateChanged(playbackState: Int) {
            val ctrl = controller ?: return
            when (playbackState) {
                Player.STATE_BUFFERING -> {
                    _state.update {
                        if (it.status == StreamLoadStatus.RESOLVING || it.status == StreamLoadStatus.RETRYING_SLOW_NETWORK) it
                        else it.copy(status = StreamLoadStatus.BUFFERING)
                    }
                }
                Player.STATE_READY -> {
                    val dur = ctrl.duration.takeIf { it > 0 }
                        ?: _state.value.streamInfo?.durationMs
                        ?: (_state.value.activeTrack?.durationSeconds ?: 0L) * 1000L
                    _state.update {
                        it.copy(
                            status = if (ctrl.playWhenReady) StreamLoadStatus.PLAYING else StreamLoadStatus.PAUSED,
                            durationMs = dur,
                            errorMessage = null,
                        )
                    }
                    prefetchNextIfEnabled()
                }
                Player.STATE_ENDED -> {
                    onTrackCompleted()
                }
                else -> Unit
            }
        }

        override fun onIsPlayingChanged(isPlaying: Boolean) {
            val ctrl = controller ?: return
            if (ctrl.playbackState == Player.STATE_READY) {
                _state.update {
                    it.copy(status = if (isPlaying) StreamLoadStatus.PLAYING else StreamLoadStatus.PAUSED)
                }
            }
        }

        override fun onPlayerError(error: PlaybackException) {
            val cur = _state.value.activeTrack ?: return
            val failedClient = _state.value.streamInfo?.clientName
            if (!failedClient.isNullOrBlank()) {
                failedClientsByVideo.getOrPut(cur.videoId) { mutableSetOf() }.add(failedClient)
            }
            val resumePos = controller?.currentPosition?.coerceAtLeast(0L) ?: _state.value.positionMs
            streamCache.remove(cur.videoId)
            schedulePersistentRecovery(cur, playEpoch, resumePos, error.localizedMessage)
        }
    }

    init {
        val token = SessionToken(context, ComponentName(context, ResonaPlaybackService::class.java))
        val future = MediaController.Builder(context, token).buildAsync()
        future.addListener({
            runCatching {
                controller = future.get().apply {
                    addListener(listener)
                    syncFromLiveSessionIfIdle(this)
                }
            }
        }, ContextCompat.getMainExecutor(context))

        scope.launch {
            while (true) {
                delay(220L)
                val ctrl = controller ?: continue
                val track = _state.value.activeTrack
                val pos = ctrl.currentPosition.coerceAtLeast(0L)
                val buf = ctrl.bufferedPosition.coerceAtLeast(0L)
                val playerDur = ctrl.duration.takeIf { it > 0 } ?: 0L
                _state.update { s ->
                    val effectiveDur = if (playerDur > 0L) playerDur else s.durationMs
                    if (s.positionMs == pos && s.bufferedMs == buf && s.durationMs == effectiveDur) s
                    else s.copy(positionMs = pos, bufferedMs = buf, durationMs = effectiveDur)
                }

                // Track >= 5s active listen before recording Recently Played and touching 10-day cache TTL
                if (track != null && ctrl.isPlaying && trackRecordedRecentId != track.videoId && pos >= 5_000L) {
                    trackRecordedRecentId = track.videoId
                    repo.recordRecentlyPlayed(track)
                    scope.launch(Dispatchers.IO) {
                        ResonaAudioCache.touch(context, track.videoId)
                    }
                }
            }
        }

        scope.launch {
            network.reconnectEvents.collect {
                val snap = _state.value
                val track = snap.activeTrack
                if (track != null && (snap.status == StreamLoadStatus.RETRYING_SLOW_NETWORK || snap.status == StreamLoadStatus.ERROR)) {
                    resolveAndStart(track, playEpoch, snap.positionMs)
                }
            }
        }
    }

    fun playTrack(track: TrackItem, queue: List<TrackItem>? = null) {
        val currentTrack = _state.value.activeTrack
        if (currentTrack != null && currentTrack.videoId != track.videoId && trackRecordedRecentId != currentTrack.videoId) {
            if (_state.value.positionMs in 500L..4_500L) {
                repo.recordQuickSkip(currentTrack.videoId)
            }
        }

        val finalQueue = when {
            queue != null && queue.isNotEmpty() -> {
                if (queue.any { it.videoId == track.videoId }) queue else listOf(track) + queue
            }
            else -> listOf(track)
        }
        val idx = finalQueue.indexOfFirst { it.videoId == track.videoId }.coerceAtLeast(0)

        playEpoch += 1L
        val epoch = playEpoch
        trackRecordedRecentId = null
        trackPlayStartMs = System.currentTimeMillis()
        resolveJob?.cancel()
        retryJob?.cancel()

        // Immediately stop prior track cleanly and reflect new track + loading spinner in UI
        controller?.pause()
        val expectedMs = (track.durationSeconds ?: 0L) * 1000L
        _state.update {
            it.copy(
                activeTrack = track,
                queue = finalQueue,
                currentQueueIndex = idx,
                status = StreamLoadStatus.RESOLVING,
                positionMs = 0L,
                bufferedMs = 0L,
                durationMs = expectedMs,
                manuallyQueuedIds = emptySet(),
                streamInfo = null,
                errorMessage = null,
            )
        }

        resolveAndStart(track, epoch, seekToMs = 0L)
        fetchRecommendationsAndLyrics(track, epoch, needRadioFill = queue == null)
        ResonaMediaBridge.notifyUiChanged()
    }

    fun appendToQueue(track: TrackItem) {
        val snap = _state.value
        if (snap.activeTrack == null) {
            playTrack(track)
            return
        }
        if (snap.activeTrack.videoId == track.videoId) return
        _state.update { s ->
            val nextQueue = if (s.queue.any { it.videoId == track.videoId }) s.queue else s.queue + track
            s.copy(
                queue = nextQueue,
                manuallyQueuedIds = s.manuallyQueuedIds + track.videoId,
            )
        }
    }

    /** Toggles manual queue status for a track. Returns true if added, false if removed. */
    fun toggleQueueTrack(track: TrackItem): Boolean {
        val snap = _state.value
        if (snap.activeTrack == null) {
            playTrack(track)
            return true
        }
        if (snap.activeTrack.videoId == track.videoId) return false
        val currentlyQueued = track.videoId in snap.manuallyQueuedIds
        return if (currentlyQueued) {
            _state.update { s ->
                val curId = s.activeTrack?.videoId
                val updatedQueue = s.queue.filterIndexed { idx, item ->
                    item.videoId != track.videoId || idx == s.currentQueueIndex
                }
                val newIdx = if (curId != null) updatedQueue.indexOfFirst { it.videoId == curId } else -1
                s.copy(
                    queue = updatedQueue,
                    currentQueueIndex = newIdx.coerceAtLeast(0),
                    manuallyQueuedIds = s.manuallyQueuedIds - track.videoId,
                )
            }
            false
        } else {
            appendToQueue(track)
            true
        }
    }

    fun mergeRecommendedTracks(seedVideoId: String, candidates: List<TrackItem>) {
        _state.update { s ->
            if (s.activeTrack?.videoId != seedVideoId && s.queue.none { it.videoId == seedVideoId }) return@update s
            val seedTrack = s.queue.firstOrNull { it.videoId == seedVideoId } ?: s.activeTrack
            val existingIds = s.queue.map { it.videoId }.toSet()
            val ranked = repo.rankRecommendations(candidates, existingIds, limit = 15, seedTrack = seedTrack)
            if (ranked.isEmpty()) s else s.copy(queue = s.queue + ranked)
        }
        prefetchNextIfEnabled()
    }

    fun reorderQueue(fromIndex: Int, toIndex: Int) {
        _state.update { s ->
            if (fromIndex !in s.queue.indices || toIndex !in s.queue.indices) return@update s
            val mutable = s.queue.toMutableList()
            val item = mutable.removeAt(fromIndex)
            mutable.add(toIndex, item)
            val activeId = s.activeTrack?.videoId
            val newIdx = mutable.indexOfFirst { it.videoId == activeId }
            s.copy(queue = mutable, currentQueueIndex = newIdx)
        }
    }

    fun removeFromQueue(index: Int) {
        _state.update { s ->
            if (index !in s.queue.indices || index == s.currentQueueIndex) return@update s
            val mutable = s.queue.toMutableList()
            val removed = mutable.removeAt(index)
            val activeId = s.activeTrack?.videoId
            val newIdx = mutable.indexOfFirst { it.videoId == activeId }
            s.copy(
                queue = mutable,
                currentQueueIndex = newIdx,
                manuallyQueuedIds = s.manuallyQueuedIds - removed.videoId,
            )
        }
    }

    fun togglePlayPause() {
        val ctrl = controller ?: return
        val s = _state.value
        if (s.activeTrack == null) return
        if (s.status == StreamLoadStatus.RETRYING_SLOW_NETWORK || s.status == StreamLoadStatus.ERROR) {
            resolveAndStart(s.activeTrack, playEpoch, s.positionMs)
            return
        }
        if (ctrl.isPlaying) {
            ctrl.pause()
            _state.update { it.copy(status = StreamLoadStatus.PAUSED) }
        } else {
            if (ctrl.playbackState == Player.STATE_ENDED) ctrl.seekTo(0L)
            ctrl.play()
            _state.update { it.copy(status = StreamLoadStatus.PLAYING) }
        }
    }

    fun seekTo(positionMs: Long) {
        val clamped = positionMs.coerceAtLeast(0L)
        _state.update { it.copy(positionMs = clamped) }
        val ctrl = controller ?: return
        if (clamped > ctrl.bufferedPosition && _state.value.status == StreamLoadStatus.PLAYING) {
            _state.update { it.copy(status = StreamLoadStatus.BUFFERING) }
        }
        ctrl.seekTo(clamped)
    }

    fun skipNext() {
        val s = _state.value
        if (s.queue.isEmpty()) return
        if (s.shuffleEnabled && s.queue.size > 1) {
            val nextIdx = (s.queue.indices.filter { it != s.currentQueueIndex }).random()
            val nextTrack = s.queue.getOrNull(nextIdx) ?: return
            switchWithinQueue(nextTrack, nextIdx)
            return
        }
        val candidate = s.currentQueueIndex + 1
        when {
            candidate < s.queue.size -> {
                val nextTrack = s.queue.getOrNull(candidate) ?: return
                switchWithinQueue(nextTrack, candidate)
                if (candidate >= s.queue.size - 3) {
                    val tail = s.queue.lastOrNull() ?: nextTrack
                    onRequestMoreRecommendations(tail, false)
                }
            }
            s.repeatMode == RepeatMode.ALL -> {
                val nextTrack = s.queue.firstOrNull() ?: return
                switchWithinQueue(nextTrack, 0)
            }
            else -> {
                val seed = s.queue.lastOrNull() ?: s.activeTrack ?: return
                _state.update { it.copy(status = StreamLoadStatus.RESOLVING, errorMessage = null) }
                onRequestMoreRecommendations(seed, true)
            }
        }
    }

    fun recoverFromEmptyNextFetch() {
        val playing = controller?.isPlaying == true
        _state.update {
            if (it.status == StreamLoadStatus.RESOLVING) {
                it.copy(status = if (playing) StreamLoadStatus.PLAYING else StreamLoadStatus.PAUSED)
            } else it
        }
    }

    fun skipPrevious() {
        val s = _state.value
        if (s.positionMs > 4_000L) {
            seekTo(0L)
            return
        }
        val prevIdx = (s.currentQueueIndex - 1).coerceAtLeast(0)
        val prevTrack = s.queue.getOrNull(prevIdx) ?: return
        switchWithinQueue(prevTrack, prevIdx)
    }

    fun playFromQueueIndex(index: Int) {
        val track = _state.value.queue.getOrNull(index) ?: return
        switchWithinQueue(track, index)
    }

    fun toggleRepeatMode() {
        _state.update { it.copy(repeatMode = it.repeatMode.cycle()) }
        ResonaMediaBridge.notifyUiChanged()
    }

    fun toggleShuffle() {
        _state.update { it.copy(shuffleEnabled = !it.shuffleEnabled) }
        ResonaMediaBridge.notifyUiChanged()
    }

    private fun syncFromLiveSessionIfIdle(ctrl: MediaController) {
        if (_state.value.activeTrack != null) return
        val item = ctrl.currentMediaItem ?: return
        val vid = item.mediaId.takeIf { it.isNotBlank() } ?: return
        val md = item.mediaMetadata
        val artistName = md.artist?.toString()?.takeIf { it.isNotBlank() } ?: "Unknown Artist"
        val restoredTrack = TrackItem(
            videoId = vid,
            title = md.title?.toString()?.takeIf { it.isNotBlank() } ?: "Playing Track",
            artists = listOf(com.resona.music.model.ArtistRef(name = artistName)),
            thumbnailUrl = md.artworkUri?.toString(),
        )
        val restoredStatus = when {
            ctrl.playbackState == Player.STATE_BUFFERING -> StreamLoadStatus.BUFFERING
            ctrl.isPlaying || ctrl.playWhenReady -> StreamLoadStatus.PLAYING
            else -> StreamLoadStatus.PAUSED
        }
        val dur = ctrl.duration.takeIf { it > 0L } ?: 0L
        val pos = ctrl.currentPosition.coerceAtLeast(0L)
        playEpoch += 1L
        val epoch = playEpoch
        _state.update {
            it.copy(
                activeTrack = restoredTrack,
                queue = listOf(restoredTrack),
                currentQueueIndex = 0,
                status = restoredStatus,
                positionMs = pos,
                durationMs = dur,
            )
        }
        ResonaMediaBridge.notifyUiChanged()
        fetchRecommendationsAndLyrics(restoredTrack, epoch, needRadioFill = true)
    }

    fun setSleepTimerMinutes(minutes: Int?) {
        sleepTimerJob?.cancel()
        if (minutes == null || minutes <= 0) {
            _state.update { it.copy(sleepTimerRemainingMs = null) }
            return
        }
        val totalMs = minutes * 60_000L
        _state.update { it.copy(sleepTimerRemainingMs = totalMs) }
        sleepTimerJob = scope.launch {
            var left = totalMs
            while (left > 0L) {
                delay(1000L)
                left = (left - 1000L).coerceAtLeast(0L)
                _state.update { it.copy(sleepTimerRemainingMs = if (left > 0L) left else null) }
            }
            controller?.pause()
            _state.update { it.copy(status = StreamLoadStatus.PAUSED, sleepTimerRemainingMs = null) }
        }
    }

    private fun switchWithinQueue(track: TrackItem, idx: Int) {
        val prev = _state.value.activeTrack
        if (prev != null && prev.videoId != track.videoId && trackRecordedRecentId != prev.videoId) {
            if (_state.value.positionMs in 500L..4_500L) repo.recordQuickSkip(prev.videoId)
        }
        playEpoch += 1L
        val epoch = playEpoch
        trackRecordedRecentId = null
        resolveJob?.cancel()
        retryJob?.cancel()
        controller?.pause()

        val expectedMs = (track.durationSeconds ?: 0L) * 1000L
        _state.update {
            it.copy(
                activeTrack = track,
                currentQueueIndex = idx,
                status = StreamLoadStatus.RESOLVING,
                positionMs = 0L,
                bufferedMs = 0L,
                durationMs = expectedMs,
                manuallyQueuedIds = it.manuallyQueuedIds - track.videoId,
                streamInfo = null,
                errorMessage = null,
            )
        }
        resolveAndStart(track, epoch, seekToMs = 0L)
        fetchRecommendationsAndLyrics(track, epoch, needRadioFill = idx >= _state.value.queue.size - 3)
        ResonaMediaBridge.notifyUiChanged()
    }

    private fun onTrackCompleted() {
        val s = _state.value
        if (s.repeatMode == RepeatMode.ONE) {
            seekTo(0L)
            controller?.play()
            return
        }
        if (s.currentQueueIndex + 1 < s.queue.size || s.repeatMode == RepeatMode.ALL) {
            skipNext()
        } else if (repo.config.value.autoplayRadio && s.activeTrack != null) {
            val seed = s.queue.lastOrNull() ?: s.activeTrack
            _state.update { it.copy(status = StreamLoadStatus.RESOLVING, errorMessage = null) }
            onRequestMoreRecommendations(seed, true)
        } else {
            _state.update { it.copy(status = StreamLoadStatus.PAUSED, positionMs = it.durationMs) }
        }
    }

    private fun resolveAndStart(track: TrackItem, epoch: Long, seekToMs: Long) {
        resolveJob?.cancel()
        resolveJob = scope.launch {
            // 1. Play permanent offline download immediately (zero network latency)
            val downloadedFile = ResonaDownloads.localFileFor(context, track.videoId)
            if (downloadedFile != null) {
                if (epoch != playEpoch) return@launch
                val ctrl = controller
                if (ctrl == null) {
                    delay(200L)
                    if (epoch == playEpoch) resolveAndStart(track, epoch, seekToMs)
                    return@launch
                }
                val artUri = ResonaDownloads.localArtworkFor(context, track.videoId)?.let(Uri::fromFile)
                    ?: track.thumbnailUrl?.let(Uri::parse)
                val meta = MediaMetadata.Builder()
                    .setTitle(track.title)
                    .setArtist(track.artistLine())
                    .setAlbumTitle(track.album?.name)
                    .setArtworkUri(artUri)
                    .build()
                val item = MediaItem.Builder()
                    .setMediaId(track.videoId)
                    .setCustomCacheKey(track.videoId)
                    .setUri(Uri.fromFile(downloadedFile))
                    .setMediaMetadata(meta)
                    .build()
                val fullDurationMs = (track.durationSeconds ?: 0L) * 1000L
                _state.update {
                    it.copy(
                        status = StreamLoadStatus.BUFFERING,
                        durationMs = if (fullDurationMs > 0L) fullDurationMs else it.durationMs,
                        errorMessage = null,
                    )
                }
                ctrl.setMediaItem(item, seekToMs)
                ctrl.prepare()
                ctrl.playWhenReady = true
                return@launch
            }

            // 2. Online resolution (cached stream URL or fast single-probe InnerTube resolve)
            val cached = streamCache[track.videoId]
            val preferM4a = repo.config.value.audioQuality == AudioQualityPref.BEST_M4A
            val excluded = failedClientsByVideo[track.videoId]?.toSet().orEmpty()
            val stream = cached ?: api.resolveAudioStream(
                videoId = track.videoId,
                preferBestM4a = preferM4a,
                excludedClients = excluded,
            ) ?: if (excluded.isNotEmpty()) {
                failedClientsByVideo.remove(track.videoId)
                api.resolveAudioStream(track.videoId, preferBestM4a = preferM4a)
            } else null

            if (epoch != playEpoch) return@launch
            if (stream == null || !isSafeHttpsUrl(stream.url)) {
                // 3. Offline fallback: play directly from 10-day SimpleCache if available
                if (ResonaAudioCache.hasCachedData(context, track.videoId)) {
                    val ctrl = controller
                    if (ctrl != null) {
                        val meta = MediaMetadata.Builder()
                            .setTitle(track.title)
                            .setArtist(track.artistLine())
                            .setAlbumTitle(track.album?.name)
                            .setArtworkUri(track.thumbnailUrl?.let(Uri::parse))
                            .build()
                        val item = MediaItem.Builder()
                            .setMediaId(track.videoId)
                            .setCustomCacheKey(track.videoId)
                            .setUri("https://offline.resona.local/${track.videoId}")
                            .setMediaMetadata(meta)
                            .build()
                        _state.update { it.copy(status = StreamLoadStatus.BUFFERING, errorMessage = null) }
                        ctrl.setMediaItem(item, seekToMs)
                        ctrl.prepare()
                        ctrl.playWhenReady = true
                        return@launch
                    }
                }
                schedulePersistentRecovery(track, epoch, seekToMs, "Reconnecting")
                return@launch
            }
            streamCache[track.videoId] = stream
            if (stream.userAgent.isNotBlank()) {
                ResonaStreamHeaders.register(stream.url, stream.userAgent)
            }

            val ctrl = controller
            if (ctrl == null) {
                delay(250L)
                if (epoch == playEpoch) resolveAndStart(track, epoch, seekToMs)
                return@launch
            }

            val meta = MediaMetadata.Builder()
                .setTitle(track.title)
                .setArtist(track.artistLine())
                .setAlbumTitle(track.album?.name)
                .setArtworkUri(track.thumbnailUrl?.let(Uri::parse))
                .build()
            val item = MediaItem.Builder()
                .setMediaId(track.videoId)
                .setCustomCacheKey(track.videoId)
                .setUri(stream.url)
                .setMediaMetadata(meta)
                .build()

            val fullDurationMs = if (stream.durationMs > 0L) stream.durationMs else (track.durationSeconds ?: 0L) * 1000L
            _state.update {
                it.copy(
                    status = StreamLoadStatus.BUFFERING,
                    streamInfo = stream,
                    durationMs = if (fullDurationMs > 0L) fullDurationMs else it.durationMs,
                    errorMessage = null,
                )
            }
            ctrl.setMediaItem(item, seekToMs)
            ctrl.prepare()
            ctrl.playWhenReady = true
        }
    }

    private fun schedulePersistentRecovery(track: TrackItem, epoch: Long, resumePosMs: Long, reason: String?) {
        retryJob?.cancel()
        _state.update {
            it.copy(status = StreamLoadStatus.RETRYING_SLOW_NETWORK, errorMessage = reason)
        }
        retryJob = scope.launch {
            var delayMs = 1500L
            while (epoch == playEpoch) {
                delay(delayMs)
                if (epoch != playEpoch) break
                val preferM4a = repo.config.value.audioQuality == AudioQualityPref.BEST_M4A
                val excluded = failedClientsByVideo[track.videoId]?.toSet().orEmpty()
                val stream = api.resolveAudioStream(
                    videoId = track.videoId,
                    preferBestM4a = preferM4a,
                    excludedClients = excluded,
                ) ?: if (excluded.isNotEmpty()) {
                    failedClientsByVideo.remove(track.videoId)
                    api.resolveAudioStream(track.videoId, preferBestM4a = preferM4a)
                } else null
                if (stream != null && epoch == playEpoch) {
                    if (stream.userAgent.isNotBlank()) ResonaStreamHeaders.register(stream.url, stream.userAgent)
                    streamCache[track.videoId] = stream
                    resolveAndStart(track, epoch, resumePosMs)
                    break
                }
                delayMs = (delayMs * 2).coerceAtMost(8000L)
            }
        }
    }

    fun reloadLyricsForActive() {
        val track = _state.value.activeTrack ?: return
        fetchRecommendationsAndLyrics(track, playEpoch, needRadioFill = false)
    }

    private fun fetchRecommendationsAndLyrics(track: TrackItem, epoch: Long, needRadioFill: Boolean) {
        onLyricsLoadingChanged(true)
        scope.launch {
            try {
                val res = api.fetchWatchNextAndLyrics(
                    videoId = track.videoId,
                    playlistId = track.playlistId,
                    titleHint = track.title,
                    artistHint = track.artistLine(),
                    durationSec = track.durationSeconds,
                )
                if (epoch == playEpoch) {
                    onLyricsLoaded(track.videoId, res.lyrics)
                }
                if ((needRadioFill || _state.value.queue.size <= 3) && repo.config.value.autoplayRadio) {
                    mergeRecommendedTracks(track.videoId, res.upNext)
                }
            } finally {
                if (epoch == playEpoch) onLyricsLoadingChanged(false)
            }
        }
    }

    private fun prefetchNextIfEnabled() {
        if (!repo.config.value.prefetchNextTrack) return
        val s = _state.value
        val nextTrack = s.queue.getOrNull(s.currentQueueIndex + 1) ?: return
        if (streamCache.containsKey(nextTrack.videoId)) return
        scope.launch {
            val preferM4a = repo.config.value.audioQuality == AudioQualityPref.BEST_M4A
            api.resolveAudioStream(nextTrack.videoId, preferBestM4a = preferM4a)?.let {
                if (it.userAgent.isNotBlank()) ResonaStreamHeaders.register(it.url, it.userAgent)
                streamCache[nextTrack.videoId] = it
            }
        }
    }
}
