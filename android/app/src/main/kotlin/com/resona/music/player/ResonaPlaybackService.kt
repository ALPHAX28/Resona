package com.resona.music.player

import android.app.Notification
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.media.audiofx.BassBoost
import android.media.audiofx.Equalizer
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import androidx.annotation.OptIn
import androidx.media3.common.AudioAttributes
import androidx.media3.common.C
import androidx.media3.common.ForwardingPlayer
import androidx.media3.common.Player
import androidx.media3.common.util.UnstableApi
import androidx.media3.database.StandaloneDatabaseProvider
import androidx.media3.datasource.DefaultDataSource
import androidx.media3.datasource.okhttp.OkHttpDataSource
import androidx.media3.exoplayer.DefaultLoadControl
import androidx.media3.exoplayer.ExoPlayer
import androidx.media3.exoplayer.analytics.AnalyticsListener
import androidx.media3.exoplayer.source.DefaultMediaSourceFactory
import androidx.media3.session.CommandButton
import androidx.media3.session.DefaultMediaNotificationProvider
import androidx.media3.session.MediaNotification
import androidx.media3.session.MediaSession
import androidx.media3.session.MediaSessionService
import androidx.media3.session.SessionCommand
import androidx.media3.session.SessionResult
import androidx.media3.datasource.cache.CacheDataSource
import androidx.media3.datasource.cache.LeastRecentlyUsedCacheEvictor
import androidx.media3.datasource.cache.SimpleCache
import com.google.common.collect.ImmutableList
import com.google.common.util.concurrent.Futures
import com.google.common.util.concurrent.ListenableFuture
import com.resona.music.MainActivity
import com.resona.music.R
import com.resona.music.model.EqualizerState
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import com.resona.music.data.sortIpv6First
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import okhttp3.Dns
import okhttp3.OkHttpClient
import java.io.File
import java.net.InetAddress
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.TimeUnit

object ResonaStreamHeaders {
    private val urlToUserAgent = ConcurrentHashMap<String, String>()
    @Volatile
    var fallbackUserAgent: String =
        "com.google.android.apps.youtube.vr.oculus/1.61.48 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip"

    fun register(streamUrl: String, userAgent: String) {
        if (streamUrl.isNotBlank() && userAgent.isNotBlank()) {
            urlToUserAgent[streamUrl] = userAgent
            fallbackUserAgent = userAgent
            if (urlToUserAgent.size > 48) {
                val oldest = urlToUserAgent.keys.firstOrNull()
                if (oldest != null && oldest != streamUrl) urlToUserAgent.remove(oldest)
            }
        }
    }

    fun userAgentFor(url: String): String = urlToUserAgent[url] ?: fallbackUserAgent
}

object ResonaAudioDsp {
    private val _state = MutableStateFlow(EqualizerState())
    val state: StateFlow<EqualizerState> = _state.asStateFlow()

    private var eq: Equalizer? = null
    private var bass: BassBoost? = null
    private var attachedSessionId: Int = 0

    val presets: Map<String, List<Int>> = linkedMapOf(
        "Flat" to listOf(0, 0, 0, 0, 0),
        "Bass Boost" to listOf(550, 350, 0, 50, 100),
        "Pop" to listOf(-100, 220, 420, 280, -100),
        "Rock" to listOf(450, 200, -150, 250, 500),
        "Vocal" to listOf(-250, 0, 380, 420, 120),
        "Acoustic" to listOf(220, 180, 120, 280, 350),
        "Late Night" to listOf(350, 150, 0, -150, -250),
    )

    @Synchronized
    fun attachToSession(sessionId: Int) {
        if (sessionId <= 0 || sessionId == attachedSessionId) return
        releaseEffects()
        attachedSessionId = sessionId
        val ok = runCatching {
            eq = Equalizer(0, sessionId)
            bass = BassBoost(0, sessionId)
            true
        }.getOrDefault(false)
        _state.value = _state.value.copy(hardwareReady = ok)
        applyCurrentToHardware()
    }

    @Synchronized
    fun update(
        enabled: Boolean = _state.value.enabled,
        presetName: String = _state.value.presetName,
        bandLevelsMb: List<Int> = _state.value.bandLevelsMb,
        bassStrength: Int = _state.value.bassStrength,
    ) {
        _state.value = _state.value.copy(
            enabled = enabled,
            presetName = presetName,
            bandLevelsMb = bandLevelsMb,
            bassStrength = bassStrength.coerceIn(0, 1000),
        )
        applyCurrentToHardware()
    }

    @Synchronized
    fun selectPreset(name: String) {
        val bands = presets[name] ?: return
        val bassVal = if (name == "Bass Boost") 550 else if (name == "Flat") 0 else _state.value.bassStrength
        update(enabled = true, presetName = name, bandLevelsMb = bands, bassStrength = bassVal)
    }

    @Synchronized
    fun setBand(bandIndex: Int, levelMb: Int) {
        val next = _state.value.bandLevelsMb.toMutableList()
        if (bandIndex in next.indices) {
            next[bandIndex] = levelMb.coerceIn(-1200, 1200)
            update(enabled = true, presetName = "Custom", bandLevelsMb = next)
        }
    }

    @Synchronized
    fun releaseEffects() {
        runCatching { eq?.release() }
        runCatching { bass?.release() }
        eq = null
        bass = null
        attachedSessionId = 0
    }

    private fun applyCurrentToHardware() {
        val snap = _state.value
        runCatching {
            eq?.let { e ->
                e.enabled = snap.enabled
                val numBands = e.numberOfBands.toInt()
                val range = e.bandLevelRange
                val minLvl = range[0].toInt()
                val maxLvl = range[1].toInt()
                for (i in 0 until numBands) {
                    val target = snap.bandLevelsMb.getOrElse(i) { 0 }.coerceIn(minLvl, maxLvl)
                    e.setBandLevel(i.toShort(), target.toShort())
                }
            }
            bass?.let { b ->
                b.enabled = snap.enabled && snap.bassStrength > 0
                if (b.strengthSupported) {
                    b.setStrength(snap.bassStrength.toShort())
                }
            }
        }
    }
}

@OptIn(UnstableApi::class)
object ResonaAudioCache {
    const val TEN_DAYS_MS = 10L * 24L * 60L * 60L * 1000L

    @Volatile
    private var instance: SimpleCache? = null
    private val metaLock = Any()
    private val json = Json { ignoreUnknownKeys = true }

    fun cacheDir(context: Context): File = File(context.cacheDir, "resona_audio_cache").apply { mkdirs() }
    private fun timestampsFile(context: Context): File = File(context.filesDir, "audio_cache_timestamps.json")

    fun get(context: Context): SimpleCache {
        return instance ?: synchronized(this) {
            instance ?: SimpleCache(
                cacheDir(context),
                LeastRecentlyUsedCacheEvictor(768L * 1024L * 1024L),
                StandaloneDatabaseProvider(context),
            ).also { instance = it }
        }
    }

    private fun readTimestampsLocked(context: Context): MutableMap<String, Long> {
        val file = timestampsFile(context)
        if (!file.isFile) return mutableMapOf()
        return runCatching {
            val obj = json.parseToJsonElement(file.readText()).jsonObject
            obj.entries.mapNotNull { (k, v) -> v.jsonPrimitive.longOrNull?.let { k to it } }.toMap().toMutableMap()
        }.getOrDefault(mutableMapOf())
    }

    private fun writeTimestampsLocked(context: Context, map: Map<String, Long>) {
        runCatching {
            val file = timestampsFile(context)
            val tmp = File(file.parentFile, "${file.name}.tmp")
            val payload = buildJsonObject {
                map.forEach { (k, v) -> put(k, v) }
            }.toString()
            tmp.writeText(payload)
            if (!tmp.renameTo(file)) {
                file.writeText(payload)
                tmp.delete()
            }
        }
    }

    fun touch(context: Context, videoId: String, nowMs: Long = System.currentTimeMillis()) {
        if (videoId.isBlank()) return
        synchronized(metaLock) {
            val map = readTimestampsLocked(context)
            map[videoId] = nowMs
            writeTimestampsLocked(context, map)
        }
    }

    fun hasCachedData(context: Context, videoId: String): Boolean {
        if (videoId.isBlank()) return false
        return runCatching {
            val sc = get(context)
            val spans = sc.getCachedSpans(videoId)
            spans.any { it.isCached && it.length > 0L }
        }.getOrDefault(false)
    }

    /** Removes cached (non-downloaded) audio entries unplayed for more than 10 days. */
    fun evictExpired(
        context: Context,
        protectedIds: Set<String> = emptySet(),
        nowMs: Long = System.currentTimeMillis(),
        maxAgeMs: Long = TEN_DAYS_MS,
    ): Int {
        var evicted = 0
        runCatching {
            val sc = get(context)
            val expiredKeys = mutableListOf<String>()
            synchronized(metaLock) {
                val map = readTimestampsLocked(context)
                val allKeys = sc.keys.toList()
                var dirty = false
                allKeys.forEach { key ->
                    if (key in protectedIds) {
                        map[key] = nowMs
                        dirty = true
                        return@forEach
                    }
                    val lastPlayed = map[key]
                    if (lastPlayed == null) {
                        map[key] = nowMs
                        dirty = true
                    } else if (nowMs - lastPlayed > maxAgeMs) {
                        expiredKeys += key
                        map.remove(key)
                        dirty = true
                    }
                }
                map.keys.toList().filter { it !in allKeys && it !in protectedIds }.forEach {
                    map.remove(it)
                    dirty = true
                }
                if (dirty) writeTimestampsLocked(context, map)
            }
            expiredKeys.forEach { key ->
                runCatching { sc.removeResource(key) }
                evicted++
            }
        }
        return evicted
    }

    fun cacheSizeBytes(context: Context): Long {
        val dir = cacheDir(context)
        return dir.walkTopDown().filter { it.isFile }.sumOf { it.length() }
    }

    fun clearCache(context: Context) {
        runCatching {
            instance?.let { sc ->
                sc.keys.toList().forEach { key -> sc.removeResource(key) }
            } ?: cacheDir(context).deleteRecursively()
            synchronized(metaLock) {
                timestampsFile(context).delete()
            }
        }
    }
}

object ResonaMediaBridge {
    @Volatile var onSkipNext: (() -> Unit)? = null
    @Volatile var onSkipPrevious: (() -> Unit)? = null
    @Volatile var onToggleLike: (() -> Unit)? = null
    @Volatile var onToggleShuffle: (() -> Unit)? = null
    @Volatile var isLikedActive: () -> Boolean = { false }
    @Volatile var isShuffleActive: () -> Boolean = { false }
    @Volatile var hasActiveTrack: () -> Boolean = { false }
    @Volatile var onRefreshSessionUi: (() -> Unit)? = null

    fun notifyUiChanged() {
        onRefreshSessionUi?.invoke()
    }
}

@OptIn(UnstableApi::class)
class ResonaPlaybackService : MediaSessionService() {
    companion object {
        private const val NOTIF_ID = 1001
        private const val CHANNEL_ID = "resona_playback_channel"
        private const val ACTION_RESTORE_NOTIFICATION = "com.resona.music.action.RESTORE_NOTIFICATION"
        private const val CMD_TOGGLE_LIKE = "com.resona.music.cmd.TOGGLE_LIKE"
        private const val CMD_TOGGLE_SHUFFLE = "com.resona.music.cmd.TOGGLE_SHUFFLE"
    }

    private var mediaSession: MediaSession? = null
    private val mainHandler = Handler(Looper.getMainLooper())

    override fun onCreate() {
        super.onCreate()

        val httpClient = OkHttpClient.Builder()
            .dns(object : Dns {
                override fun lookup(hostname: String): List<InetAddress> =
                    sortIpv6First(Dns.SYSTEM.lookup(hostname))
            })
            .connectTimeout(10, TimeUnit.SECONDS)
            .readTimeout(20, TimeUnit.SECONDS)
            .retryOnConnectionFailure(true)
            .addInterceptor { chain ->
                val req = chain.request()
                val ua = ResonaStreamHeaders.userAgentFor(req.url.toString())
                val updated = req.newBuilder()
                    .header("User-Agent", ua)
                    .header("Accept", "*/*")
                    .build()
                chain.proceed(updated)
            }
            .build()

        val httpFactory = OkHttpDataSource.Factory(httpClient)

        val upstreamFactory = DefaultDataSource.Factory(this, httpFactory)
        val cacheFactory = CacheDataSource.Factory()
            .setCache(ResonaAudioCache.get(this))
            .setUpstreamDataSourceFactory(upstreamFactory)
            .setFlags(CacheDataSource.FLAG_IGNORE_CACHE_ON_ERROR)

        // Start playback within ~600ms of initial chunks while streaming remaining song in background
        val loadControl = DefaultLoadControl.Builder()
            .setBufferDurationsMs(
                /* minBufferMs = */ 15_000,
                /* maxBufferMs = */ 60_000,
                /* bufferForPlaybackMs = */ 600,
                /* bufferForPlaybackAfterRebufferMs = */ 1_500,
            )
            .setPrioritizeTimeOverSizeThresholds(true)
            .build()

        val exoPlayer = ExoPlayer.Builder(this)
            .setMediaSourceFactory(DefaultMediaSourceFactory(cacheFactory))
            .setLoadControl(loadControl)
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setContentType(C.AUDIO_CONTENT_TYPE_MUSIC)
                    .setUsage(C.USAGE_MEDIA)
                    .build(),
                /* handleAudioFocus = */ true,
            )
            .setHandleAudioBecomingNoisy(true)
            .setWakeMode(C.WAKE_MODE_NETWORK)
            .build()

        ResonaAudioDsp.attachToSession(exoPlayer.audioSessionId)
        exoPlayer.addAnalyticsListener(object : AnalyticsListener {
            override fun onAudioSessionIdChanged(
                eventTime: AnalyticsListener.EventTime,
                audioSessionId: Int,
            ) {
                ResonaAudioDsp.attachToSession(audioSessionId)
            }
        })

        // Expose Previous + Next unconditionally so Android's Media Card always renders full transport
        val sessionPlayer = object : ForwardingPlayer(exoPlayer) {
            override fun getAvailableCommands(): Player.Commands =
                super.getAvailableCommands()
                    .buildUpon()
                    .addAll(
                        Player.COMMAND_SEEK_TO_PREVIOUS,
                        Player.COMMAND_SEEK_TO_NEXT,
                        Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM,
                        Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM,
                    )
                    .build()

            override fun isCommandAvailable(command: Int): Boolean {
                return when (command) {
                    Player.COMMAND_SEEK_TO_PREVIOUS,
                    Player.COMMAND_SEEK_TO_NEXT,
                    Player.COMMAND_SEEK_TO_PREVIOUS_MEDIA_ITEM,
                    Player.COMMAND_SEEK_TO_NEXT_MEDIA_ITEM -> true
                    else -> super.isCommandAvailable(command)
                }
            }

            override fun seekToNext() {
                ResonaMediaBridge.onSkipNext?.invoke() ?: super.seekToNext()
            }

            override fun seekToNextMediaItem() {
                ResonaMediaBridge.onSkipNext?.invoke() ?: super.seekToNextMediaItem()
            }

            override fun seekToPrevious() {
                ResonaMediaBridge.onSkipPrevious?.invoke() ?: super.seekToPrevious()
            }

            override fun seekToPreviousMediaItem() {
                ResonaMediaBridge.onSkipPrevious?.invoke() ?: super.seekToPreviousMediaItem()
            }
        }

        val openAppIntent = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
            },
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )

        val likeCmd = SessionCommand(CMD_TOGGLE_LIKE, Bundle.EMPTY)
        val shuffleCmd = SessionCommand(CMD_TOGGLE_SHUFFLE, Bundle.EMPTY)

        val callback = object : MediaSession.Callback {
            override fun onConnect(
                session: MediaSession,
                controller: MediaSession.ControllerInfo,
            ): MediaSession.ConnectionResult {
                val base = super.onConnect(session, controller)
                val sessionCmds = base.availableSessionCommands
                    .buildUpon()
                    .add(likeCmd)
                    .add(shuffleCmd)
                    .build()
                return MediaSession.ConnectionResult.AcceptedResultBuilder(session)
                    .setAvailableSessionCommands(sessionCmds)
                    .setAvailablePlayerCommands(base.availablePlayerCommands)
                    .setCustomLayout(buildCustomButtons())
                    .build()
            }

            override fun onCustomCommand(
                session: MediaSession,
                controller: MediaSession.ControllerInfo,
                customCommand: SessionCommand,
                args: Bundle,
            ): ListenableFuture<SessionResult> {
                when (customCommand.customAction) {
                    CMD_TOGGLE_LIKE -> ResonaMediaBridge.onToggleLike?.invoke()
                    CMD_TOGGLE_SHUFFLE -> ResonaMediaBridge.onToggleShuffle?.invoke()
                }
                refreshNotificationAndLayout()
                return Futures.immediateFuture(SessionResult(SessionResult.RESULT_SUCCESS))
            }
        }

        mediaSession = MediaSession.Builder(this, sessionPlayer)
            .setSessionActivity(openAppIntent)
            .setCallback(callback)
            .setCustomLayout(buildCustomButtons())
            .build()

        val delegateProvider = DefaultMediaNotificationProvider.Builder(this)
            .setChannelId(CHANNEL_ID)
            .setChannelName(R.string.app_name)
            .setNotificationId(NOTIF_ID)
            .build()
            .apply {
                setSmallIcon(R.drawable.ic_resona_wave)
            }

        val restoreIntent = PendingIntent.getService(
            this,
            42,
            Intent(this, ResonaPlaybackService::class.java).apply { action = ACTION_RESTORE_NOTIFICATION },
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )

        setMediaNotificationProvider(object : MediaNotification.Provider {
            override fun createNotification(
                mediaSession: MediaSession,
                customLayout: ImmutableList<CommandButton>,
                actionFactory: MediaNotification.ActionFactory,
                onNotificationChangedCallback: MediaNotification.Provider.Callback,
            ): MediaNotification {
                val mediaNotif = delegateProvider.createNotification(
                    mediaSession,
                    customLayout,
                    actionFactory,
                    onNotificationChangedCallback,
                )
                val isSessionActive = mediaSession.player.mediaItemCount > 0 || ResonaMediaBridge.hasActiveTrack()
                if (isSessionActive) {
                    mediaNotif.notification.flags = mediaNotif.notification.flags or
                        Notification.FLAG_ONGOING_EVENT or
                        Notification.FLAG_NO_CLEAR
                    mediaNotif.notification.deleteIntent = restoreIntent
                }
                return mediaNotif
            }

            override fun handleCustomCommand(
                session: MediaSession,
                action: String,
                extras: Bundle,
            ): Boolean = delegateProvider.handleCustomCommand(session, action, extras)
        })

        ResonaMediaBridge.onRefreshSessionUi = {
            mainHandler.post { refreshNotificationAndLayout() }
        }
    }

    private fun buildCustomButtons(): List<CommandButton> {
        val liked = ResonaMediaBridge.isLikedActive()
        val shuffleOn = ResonaMediaBridge.isShuffleActive()

        val likeBtn = CommandButton.Builder(
            if (liked) CommandButton.ICON_HEART_FILLED else CommandButton.ICON_HEART_UNFILLED,
        )
            .setCustomIconResId(if (liked) R.drawable.ic_notif_heart_filled else R.drawable.ic_notif_heart_outline)
            .setSessionCommand(SessionCommand(CMD_TOGGLE_LIKE, Bundle.EMPTY))
            .setDisplayName(if (liked) "Unlike" else "Like")
            .build()

        val shuffleBtn = CommandButton.Builder(
            if (shuffleOn) CommandButton.ICON_SHUFFLE_ON else CommandButton.ICON_SHUFFLE_OFF,
        )
            .setCustomIconResId(R.drawable.ic_notif_shuffle)
            .setSessionCommand(SessionCommand(CMD_TOGGLE_SHUFFLE, Bundle.EMPTY))
            .setDisplayName(if (shuffleOn) "Shuffle On" else "Shuffle Off")
            .build()

        return listOf(likeBtn, shuffleBtn)
    }

    private fun refreshNotificationAndLayout() {
        val session = mediaSession ?: return
        session.setCustomLayout(buildCustomButtons())
        onUpdateNotification(session, true)
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_RESTORE_NOTIFICATION) {
            mediaSession?.let { session ->
                if (session.player.mediaItemCount > 0 || ResonaMediaBridge.hasActiveTrack()) {
                    refreshNotificationAndLayout()
                }
            }
            return START_STICKY
        }
        return super.onStartCommand(intent, flags, startId)
    }

    override fun onUpdateNotification(session: MediaSession, startInForegroundRequired: Boolean) {
        val keepForeground = startInForegroundRequired ||
            session.player.playWhenReady ||
            session.player.mediaItemCount > 0 ||
            ResonaMediaBridge.hasActiveTrack()
        super.onUpdateNotification(session, keepForeground)
    }

    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = mediaSession

    override fun onTaskRemoved(rootIntent: Intent?) {
        val player = mediaSession?.player
        if (player == null || (!player.playWhenReady && player.playbackState != Player.STATE_BUFFERING)) {
            stopSelf()
        }
    }

    override fun onDestroy() {
        ResonaMediaBridge.onRefreshSessionUi = null
        ResonaAudioDsp.releaseEffects()
        mediaSession?.run {
            player.release()
            release()
            mediaSession = null
        }
        super.onDestroy()
    }
}
