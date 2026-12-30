package com.resona.music

import android.app.Application
import android.content.Context
import coil3.ImageLoader
import coil3.SingletonImageLoader
import coil3.disk.DiskCache
import coil3.memory.MemoryCache
import coil3.network.okhttp.OkHttpNetworkFetcherFactory
import coil3.request.crossfade
import com.resona.music.data.InnerTubeClient
import com.resona.music.data.LocalLibraryRepository
import com.resona.music.data.NetworkMonitor
import com.resona.music.data.sortIpv6First
import com.resona.music.model.ArtistDetailData
import com.resona.music.model.CatalogShelf
import com.resona.music.model.ExploreData
import com.resona.music.model.LyricsData
import com.resona.music.model.SearchFilter
import com.resona.music.model.TrackItem
import com.resona.music.player.PlaybackController
import com.resona.music.player.ResonaAudioCache
import com.resona.music.player.ResonaDownloads
import com.resona.music.player.ResonaMediaBridge
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import okhttp3.Dispatcher
import okhttp3.Dns
import okhttp3.OkHttpClient
import okio.Path.Companion.toOkioPath
import java.io.File
import java.net.InetAddress
import java.util.concurrent.TimeUnit

class ResonaCore(appContext: Context) {
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    val api = InnerTubeClient(appContext)
    val repo = LocalLibraryRepository(appContext)
    val network = NetworkMonitor(appContext)

    val homeShelves = MutableStateFlow<List<CatalogShelf>>(emptyList())
    val exploreData = MutableStateFlow<ExploreData?>(null)
    val nowPlayingArtistInfo = MutableStateFlow<ArtistDetailData?>(null)
    val lyrics = MutableStateFlow<LyricsData?>(null)
    val lyricsTrackId = MutableStateFlow<String?>(null)
    val lyricsLoading = MutableStateFlow(false)
    val loadingMoreQueue = MutableStateFlow(false)

    @Volatile private var pendingAdvanceAfterLoad = false
    private var queueFillJob: kotlinx.coroutines.Job? = null

    val player: PlaybackController = PlaybackController(
        context = appContext,
        api = api,
        repo = repo,
        network = network,
        onRequestMoreRecommendations = { seed, playNext -> loadMoreQueueRecommendations(seed, playNext) },
        onLyricsLoadingChanged = { loading -> lyricsLoading.value = loading },
        onLyricsLoaded = { vid, lyr ->
            if (player.state.value.activeTrack?.videoId == vid) {
                lyricsTrackId.value = vid
                lyrics.value = lyr
                lyricsLoading.value = false
            }
        },
    )

    init {
        ResonaMediaBridge.onSkipNext = { player.skipNext() }
        ResonaMediaBridge.onSkipPrevious = { player.skipPrevious() }
        ResonaMediaBridge.onToggleShuffle = { player.toggleShuffle() }
        ResonaMediaBridge.onToggleLike = {
            player.state.value.activeTrack?.let { trk ->
                repo.toggleLike(trk)
                ResonaMediaBridge.notifyUiChanged()
            }
        }
        ResonaMediaBridge.isLikedActive = {
            player.state.value.activeTrack?.let { repo.isLiked(it.videoId) } ?: false
        }
        ResonaMediaBridge.isShuffleActive = { player.state.value.shuffleEnabled }
        ResonaMediaBridge.hasActiveTrack = { player.state.value.activeTrack != null }
        scope.launch(Dispatchers.IO) {
            ResonaDownloads.ensureLoaded(appContext)
            val protected = ResonaDownloads.downloadedIdSet(appContext)
            ResonaAudioCache.evictExpired(appContext, protectedIds = protected)
        }
    }

    fun loadMoreQueueRecommendations(seedTrack: TrackItem? = null, playNextAfterAppend: Boolean = false) {
        if (playNextAfterAppend) {
            pendingAdvanceAfterLoad = true
        }
        if (loadingMoreQueue.value && queueFillJob?.isActive == true) return
        val s = player.state.value
        val seed = seedTrack ?: s.queue.lastOrNull() ?: s.activeTrack ?: run {
            pendingAdvanceAfterLoad = false
            return
        }
        queueFillJob = scope.launch {
            loadingMoreQueue.value = true
            try {
                val prevCount = player.state.value.queue.size
                val res = api.fetchWatchNextAndLyrics(
                    videoId = seed.videoId,
                    playlistId = seed.playlistId,
                    titleHint = seed.title,
                    artistHint = seed.artistLine(),
                    durationSec = seed.durationSeconds,
                )
                player.mergeRecommendedTracks(seed.videoId, res.upNext)

                if (player.state.value.queue.size - prevCount < 5) {
                    val artistQuery = seed.artistLine()
                        .takeIf { it.isNotBlank() && it != "Unknown Artist" }
                        ?: seed.title
                    val fallback = runCatching {
                        api.search("$artistQuery hits", SearchFilter.SONGS).tracks
                    }.getOrDefault(emptyList())
                    if (fallback.isNotEmpty()) {
                        player.mergeRecommendedTracks(seed.videoId, fallback)
                    }
                }
            } finally {
                loadingMoreQueue.value = false
                val shouldAdvance = pendingAdvanceAfterLoad
                pendingAdvanceAfterLoad = false
                if (shouldAdvance) {
                    val cur = player.state.value
                    if (cur.currentQueueIndex + 1 < cur.queue.size) {
                        player.skipNext()
                    } else {
                        player.recoverFromEmptyNextFetch()
                    }
                }
            }
        }
    }
}

class ResonaApplication : Application(), SingletonImageLoader.Factory {
    val core: ResonaCore by lazy { ResonaCore(applicationContext) }
    override fun newImageLoader(context: Context): ImageLoader {
        val dispatcher = Dispatcher().apply {
            maxRequests = 64
            maxRequestsPerHost = 16
        }
        val imageHttp = OkHttpClient.Builder()
            .dns(object : Dns {
                override fun lookup(hostname: String): List<InetAddress> =
                    sortIpv6First(Dns.SYSTEM.lookup(hostname))
            })
            .dispatcher(dispatcher)
            .connectTimeout(8, TimeUnit.SECONDS)
            .readTimeout(12, TimeUnit.SECONDS)
            .retryOnConnectionFailure(true)
            .build()

        return ImageLoader.Builder(context)
            .components {
                add(OkHttpNetworkFetcherFactory(callFactory = { imageHttp }))
            }
            .memoryCache {
                MemoryCache.Builder()
                    .maxSizePercent(context, 0.25)
                    .build()
            }
            .diskCache {
                DiskCache.Builder()
                    .directory(File(context.cacheDir, "image_cache").toOkioPath())
                    .maxSizeBytes(160L * 1024L * 1024L)
                    .build()
            }
            .crossfade(true)
            .build()
    }
}
