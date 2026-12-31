package com.resona.music.viewmodel

import android.app.Application
import android.content.Intent
import android.media.audiofx.AudioEffect
import androidx.compose.ui.graphics.Color
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.palette.graphics.Palette
import coil3.ImageLoader
import coil3.SingletonImageLoader
import coil3.disk.DiskCache
import coil3.request.ImageRequest
import coil3.request.allowHardware
import coil3.toBitmap
import com.resona.music.ResonaApplication
import com.resona.music.data.InnerTubeClient
import com.resona.music.data.LocalLibraryRepository
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.AlbumDetailData
import com.resona.music.model.AppConfig
import com.resona.music.model.AppThemeMode
import com.resona.music.model.ArtistDetailData
import com.resona.music.model.AudioQualityPref
import com.resona.music.model.BackdropStyle
import com.resona.music.model.CatalogShelf
import com.resona.music.model.DiscoverTab
import com.resona.music.model.ExploreData
import com.resona.music.model.LibraryTab
import com.resona.music.model.LocalPlaylist
import com.resona.music.model.LyricsData
import com.resona.music.model.MainTab
import com.resona.music.model.MediaCardItem
import com.resona.music.model.NowPlayingTab
import com.resona.music.model.PlaybackUiState
import com.resona.music.model.PlaylistDetailData
import com.resona.music.model.PodcastDetailData
import com.resona.music.model.SearchFilter
import com.resona.music.model.SearchResponseData
import com.resona.music.model.TrackItem
import com.resona.music.model.canonicalTrackKey
import com.resona.music.model.isCleanEditTitle
import com.resona.music.player.PlaybackController
import com.resona.music.player.ReleaseUpdateInfo
import com.resona.music.player.ResonaAudioCache
import com.resona.music.player.ResonaDownloads
import com.resona.music.player.ResonaMediaBridge
import com.resona.music.player.ResonaNotifications
import com.resona.music.player.ResonaUpdater
import com.resona.music.player.UpdateState
import com.resona.music.ui.theme.ResonaWaveMint
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import okio.Path.Companion.toOkioPath
import java.io.File

sealed interface ResonaScreenRoute {
    data object Home : ResonaScreenRoute
    data object Discover : ResonaScreenRoute
    data object Library : ResonaScreenRoute
    data object Liked : ResonaScreenRoute
    data object History : ResonaScreenRoute
    data class MoodPlaylists(val title: String, val params: String) : ResonaScreenRoute
    data class Artist(val channelId: String) : ResonaScreenRoute
    data class Album(val browseId: String) : ResonaScreenRoute
    data class Playlist(val playlistId: String) : ResonaScreenRoute
    data class Podcast(val podcastId: String) : ResonaScreenRoute
    data object AccountSettings : ResonaScreenRoute
}

sealed interface ActiveBottomSheet {
    data class TrackActions(val track: TrackItem) : ActiveBottomSheet
    data class AddToPlaylist(val track: TrackItem) : ActiveBottomSheet
    data class SongInfo(val track: TrackItem) : ActiveBottomSheet
    data class CreatePlaylist(val initialTrack: TrackItem? = null) : ActiveBottomSheet
    data object SleepTimer : ActiveBottomSheet
    data object Equalizer : ActiveBottomSheet
}

class ResonaViewModel(application: Application) : AndroidViewModel(application) {
    private val appContext = application.applicationContext
    private val core = (application as ResonaApplication).core
    val api: InnerTubeClient = core.api
    val repo: LocalLibraryRepository = core.repo
    val network: NetworkMonitor = core.network

    val config: StateFlow<AppConfig> = repo.config
    val isOnline: StateFlow<Boolean> = network.isOnline

    private val _routeStack = MutableStateFlow<List<ResonaScreenRoute>>(listOf(ResonaScreenRoute.Home))
    val currentRoute: MutableStateFlow<ResonaScreenRoute> = MutableStateFlow(ResonaScreenRoute.Home)

    private val _activeAccent = MutableStateFlow(ResonaWaveMint)
    val activeAccent: StateFlow<Color> = _activeAccent.asStateFlow()

    // Home & Discover (process-persisted)
    private val _homeShelves = core.homeShelves
    val homeShelves: StateFlow<List<CatalogShelf>> = _homeShelves.asStateFlow()
    private val _homeLoading = MutableStateFlow(_homeShelves.value.isEmpty())
    val homeLoading: StateFlow<Boolean> = _homeLoading.asStateFlow()

    private val _exploreData = core.exploreData
    val exploreData: StateFlow<ExploreData?> = _exploreData.asStateFlow()
    private val _exploreLoading = MutableStateFlow(false)
    val exploreLoading: StateFlow<Boolean> = _exploreLoading.asStateFlow()
    private val _discoverTab = MutableStateFlow(DiscoverTab.ALL)
    val discoverTab: StateFlow<DiscoverTab> = _discoverTab.asStateFlow()
    private val _discoverFilter = MutableStateFlow("")
    val discoverFilter: StateFlow<String> = _discoverFilter.asStateFlow()

    private val _moodShelves = MutableStateFlow<List<CatalogShelf>>(emptyList())
    val moodShelves: StateFlow<List<CatalogShelf>> = _moodShelves.asStateFlow()
    private val _moodLoading = MutableStateFlow(false)
    val moodLoading: StateFlow<Boolean> = _moodLoading.asStateFlow()

    // Library
    private val _libraryTab = MutableStateFlow(LibraryTab.PLAYLISTS)
    val libraryTab: StateFlow<LibraryTab> = _libraryTab.asStateFlow()

    // Search
    private val _searchExpanded = MutableStateFlow(false)
    val searchExpanded: StateFlow<Boolean> = _searchExpanded.asStateFlow()
    private val _searchQuery = MutableStateFlow("")
    val searchQuery: StateFlow<String> = _searchQuery.asStateFlow()
    private val _searchFilter = MutableStateFlow(SearchFilter.ALL)
    val searchFilter: StateFlow<SearchFilter> = _searchFilter.asStateFlow()
    private val _searchSuggestions = MutableStateFlow<List<String>>(emptyList())
    val searchSuggestions: StateFlow<List<String>> = _searchSuggestions.asStateFlow()
    private val _searchResults = MutableStateFlow<SearchResponseData?>(null)
    val searchResults: StateFlow<SearchResponseData?> = _searchResults.asStateFlow()
    private val _searchLoading = MutableStateFlow(false)
    val searchLoading: StateFlow<Boolean> = _searchLoading.asStateFlow()
    private var searchJob: Job? = null

    // Detail screens
    private val _artistDetail = MutableStateFlow<ArtistDetailData?>(null)
    val artistDetail: StateFlow<ArtistDetailData?> = _artistDetail.asStateFlow()
    private val _nowPlayingArtistInfo = core.nowPlayingArtistInfo
    val nowPlayingArtistInfo: StateFlow<ArtistDetailData?> = _nowPlayingArtistInfo.asStateFlow()
    private val _albumDetail = MutableStateFlow<AlbumDetailData?>(null)
    val albumDetail: StateFlow<AlbumDetailData?> = _albumDetail.asStateFlow()
    private val _playlistDetail = MutableStateFlow<PlaylistDetailData?>(null)
    val playlistDetail: StateFlow<PlaylistDetailData?> = _playlistDetail.asStateFlow()
    private val _podcastDetail = MutableStateFlow<PodcastDetailData?>(null)
    val podcastDetail: StateFlow<PodcastDetailData?> = _podcastDetail.asStateFlow()
    private val _detailLoading = MutableStateFlow(false)
    val detailLoading: StateFlow<Boolean> = _detailLoading.asStateFlow()

    // Now Playing Stage & Modals (process-persisted playback/lyrics)
    private val _nowPlayingOpen = MutableStateFlow(false)
    val nowPlayingOpen: StateFlow<Boolean> = _nowPlayingOpen.asStateFlow()
    private val _nowPlayingTab = MutableStateFlow(NowPlayingTab.PLAYER)
    val nowPlayingTab: StateFlow<NowPlayingTab> = _nowPlayingTab.asStateFlow()
    private val _lyrics = core.lyrics
    val lyrics: StateFlow<LyricsData?> = _lyrics.asStateFlow()
    private val _lyricsTrackId = core.lyricsTrackId
    val lyricsLoading: StateFlow<Boolean> = core.lyricsLoading.asStateFlow()
    private val _loadingMoreQueue = core.loadingMoreQueue
    val loadingMoreQueue: StateFlow<Boolean> = _loadingMoreQueue.asStateFlow()

    private val _activeSheet = MutableStateFlow<ActiveBottomSheet?>(null)
    val activeSheet: StateFlow<ActiveBottomSheet?> = _activeSheet.asStateFlow()

    private val _toastMessage = MutableSharedFlow<String>(extraBufferCapacity = 8)
    val toastMessage: SharedFlow<String> = _toastMessage.asSharedFlow()

    private var lastLoadedArtistId: String? = null

    val player: PlaybackController = core.player
    val playback: StateFlow<PlaybackUiState> = player.state
    val downloadedTracks: StateFlow<List<TrackItem>> = ResonaDownloads.downloads
    val downloadingIds: StateFlow<Set<String>> = ResonaDownloads.downloadingIds
    val updateState: StateFlow<UpdateState> = ResonaUpdater.state
    val updatePromptDialog: StateFlow<Boolean> = ResonaUpdater.promptDialog

    private val artistPreviewCache = mutableMapOf<String, ArtistDetailData>()

    init {
        viewModelScope.launch(Dispatchers.IO) { ResonaDownloads.ensureLoaded(appContext) }
        loadHome(force = false)
        loadExploreIfNeeded()
        observeActiveArtworkForAccent()
        observeNetworkForRecovery()
        if (ResonaUpdater.isReleaseBuild) {
            viewModelScope.launch {
                ResonaUpdater.checkForUpdate(
                    context = appContext,
                    autoUpdateEnabled = config.value.autoUpdate,
                    isPlaybackActive = playback.value.isPlaying,
                    manualCheck = false,
                )
            }
        }
    }

    private fun observeActiveArtworkForAccent() {
        var lastTrackId: String? = null
        viewModelScope.launch {
            playback.collect { snap ->
                val track = snap.activeTrack
                if (track == null || track.videoId == lastTrackId) return@collect
                lastTrackId = track.videoId
                if (_lyricsTrackId.value != track.videoId) {
                    _lyrics.value = null
                }
                extractAccentFromUrl(track.thumbnailUrl)

                // Pre-load artist details specifically for the active track's Info pane
                val chId = track.artists.firstOrNull()?.id
                if (chId != null && chId != lastLoadedArtistId) {
                    lastLoadedArtistId = chId
                    _nowPlayingArtistInfo.value = null
                    viewModelScope.launch {
                        api.fetchArtist(chId)?.let { data ->
                            artistPreviewCache[chId.lowercase()] = data
                            artistPreviewCache[data.channelId.lowercase()] = data
                            if (playback.value.activeTrack?.artists?.firstOrNull()?.id == chId) {
                                _nowPlayingArtistInfo.value = data
                            }
                        }
                    }
                } else if (chId == null) {
                    lastLoadedArtistId = null
                    _nowPlayingArtistInfo.value = null
                }
            }
        }
    }

    private fun observeNetworkForRecovery() {
        viewModelScope.launch {
            network.reconnectEvents.collect {
                if (_homeShelves.value.isEmpty()) loadHome(force = true)
                if (_exploreData.value == null) loadExploreIfNeeded(force = true)
            }
        }
    }

    private fun extractAccentFromUrl(url: String?) {
        if (!config.value.dynamicAlbumAccent || url.isNullOrBlank()) {
            _activeAccent.value = ResonaWaveMint
            return
        }
        viewModelScope.launch(Dispatchers.IO) {
            runCatching {
                val loader = SingletonImageLoader.get(appContext)
                val req = ImageRequest.Builder(appContext)
                    .data(url)
                    .allowHardware(false)
                    .size(96, 96)
                    .build()
                val drawable = loader.execute(req).image ?: return@runCatching
                val bmp = drawable.toBitmap()
                val palette = Palette.from(bmp).generate()
                val vibrant = palette.vibrantSwatch?.rgb
                    ?: palette.lightVibrantSwatch?.rgb
                    ?: palette.dominantSwatch?.rgb
                if (vibrant != null) {
                    _activeAccent.value = Color(vibrant)
                }
            }
        }
    }

    fun showToast(msg: String) {
        _toastMessage.tryEmit(msg)
    }

    // --- Navigation ---
    fun selectMainTab(tab: MainTab) {
        _searchExpanded.value = false
        val target = when (tab) {
            MainTab.HOME -> ResonaScreenRoute.Home
            MainTab.DISCOVER -> ResonaScreenRoute.Discover
            MainTab.LIBRARY -> ResonaScreenRoute.Library
            MainTab.LIKED -> ResonaScreenRoute.Liked
        }
        _routeStack.value = listOf(target)
        currentRoute.value = target
        if (target == ResonaScreenRoute.Home && _homeShelves.value.isEmpty()) loadHome(false)
        if (target == ResonaScreenRoute.Discover && _exploreData.value == null) loadExploreIfNeeded()
    }

    fun navigate(route: ResonaScreenRoute) {
        _searchExpanded.value = false
        _nowPlayingOpen.value = false
        if (currentRoute.value == route) return
        _routeStack.value = _routeStack.value + route
        currentRoute.value = route
        when (route) {
            is ResonaScreenRoute.MoodPlaylists -> loadMoodPlaylists(route.params, route.title)
            is ResonaScreenRoute.Artist -> loadArtist(route.channelId)
            is ResonaScreenRoute.Album -> loadAlbum(route.browseId)
            is ResonaScreenRoute.Playlist -> loadPlaylist(route.playlistId)
            is ResonaScreenRoute.Podcast -> loadPodcast(route.podcastId)
            else -> Unit
        }
    }

    fun canGoBack(): Boolean = _routeStack.value.size > 1

    fun goBack(): Boolean {
        if (_activeSheet.value != null) {
            _activeSheet.value = null
            return true
        }
        if (_nowPlayingOpen.value) {
            _nowPlayingOpen.value = false
            return true
        }
        if (_searchExpanded.value) {
            _searchExpanded.value = false
            return true
        }
        val stack = _routeStack.value
        if (stack.size <= 1) return false
        val next = stack.dropLast(1)
        _routeStack.value = next
        currentRoute.value = next.last()
        return true
    }

    fun openNowPlaying(initialTab: NowPlayingTab = NowPlayingTab.PLAYER) {
        _nowPlayingTab.value = initialTab
        _nowPlayingOpen.value = true
    }

    fun collapseNowPlaying() {
        _nowPlayingOpen.value = false
    }

    fun selectNowPlayingTab(tab: NowPlayingTab) {
        _nowPlayingTab.value = tab
    }

    fun openSearch() {
        searchJob?.cancel()
        _searchQuery.value = ""
        _searchSuggestions.value = emptyList()
        _searchResults.value = null
        _searchLoading.value = false
        _searchExpanded.value = true
    }

    fun closeSearch() {
        searchJob?.cancel()
        _searchExpanded.value = false
        _searchQuery.value = ""
        _searchSuggestions.value = emptyList()
        _searchResults.value = null
        _searchLoading.value = false
    }

    fun retryLyricsLookup() {
        player.reloadLyricsForActive()
    }

    fun openArtist(artist: com.resona.music.model.ArtistRef) {
        val bid = artist.id?.takeIf { it.isNotBlank() }
        if (bid != null) {
            navigate(ResonaScreenRoute.Artist(bid))
            return
        }
        val name = artist.name.trim()
        if (name.isEmpty()) return
        viewModelScope.launch {
            val res = api.search(name, SearchFilter.ARTISTS)
            val hit = resolveBestArtistChannelId(name, res.artists)
            if (hit != null) {
                navigate(ResonaScreenRoute.Artist(hit))
            } else {
                _nowPlayingOpen.value = false
                _searchExpanded.value = true
                submitSearch(name)
            }
        }
    }

    fun openMood(title: String, params: String = "") {
        navigate(ResonaScreenRoute.MoodPlaylists(title = title.trim().ifBlank { "Mood" }, params = params))
    }

    suspend fun fetchArtistPreview(artist: com.resona.music.model.ArtistRef): ArtistDetailData? {
        val key = (artist.id?.takeIf { it.isNotBlank() } ?: artist.name).trim().lowercase()
        if (key.isEmpty()) return null
        artistPreviewCache[key]?.let { return it }
        val channelId = artist.id?.takeIf { it.isNotBlank() } ?: run {
            val hit = api.search(artist.name, SearchFilter.ARTISTS)
            resolveBestArtistChannelId(artist.name, hit.artists) ?: return null
        }
        artistPreviewCache[channelId.lowercase()]?.let { cached ->
            artistPreviewCache[key] = cached
            return cached
        }
        val fetched = api.fetchArtist(channelId) ?: return null
        artistPreviewCache[key] = fetched
        artistPreviewCache[channelId.lowercase()] = fetched
        return fetched
    }

    // --- Catalog Loaders (always-on persistent retry) ---
    fun loadHome(force: Boolean = false) {
        if (!force && _homeShelves.value.isNotEmpty()) return
        viewModelScope.launch {
            _homeLoading.value = true
            var attempts = 0
            while (attempts < 4) {
                val res = api.fetchHome(config.value.countryCode)
                if (res.isNotEmpty()) {
                    _homeShelves.value = res
                    _homeLoading.value = false
                    return@launch
                }
                attempts++
                delay((attempts * 1500L).coerceAtMost(5000L))
            }
            _homeLoading.value = false
        }
    }

    fun loadExploreIfNeeded(force: Boolean = false) {
        if (!force && _exploreData.value != null) return
        viewModelScope.launch {
            _exploreLoading.value = true
            var attempts = 0
            while (attempts < 4) {
                val data = api.fetchExplore(config.value.countryCode)
                if (data.chartSongs.isNotEmpty() || data.trending.isNotEmpty() || data.moodGroups.isNotEmpty()) {
                    _exploreData.value = data
                    _exploreLoading.value = false
                    return@launch
                }
                attempts++
                delay((attempts * 1500L).coerceAtMost(5000L))
            }
            _exploreLoading.value = false
        }
    }

    fun selectDiscoverTab(tab: DiscoverTab) {
        _discoverTab.value = tab
    }

    fun updateDiscoverFilter(q: String) {
        _discoverFilter.value = q
    }

    fun selectLibraryTab(tab: LibraryTab) {
        _libraryTab.value = tab
    }

    private fun loadMoodPlaylists(params: String, titleFallback: String = "") {
        viewModelScope.launch {
            _moodLoading.value = true
            _moodShelves.value = emptyList()
            _moodShelves.value = api.fetchMoodPlaylists(params, titleFallback)
            _moodLoading.value = false
        }
    }

    private fun loadArtist(channelId: String) {
        viewModelScope.launch {
            _detailLoading.value = true
            _artistDetail.value = null
            _artistDetail.value = api.fetchArtist(channelId)
            _detailLoading.value = false
        }
    }

    private fun loadAlbum(browseId: String) {
        val preloaded = _albumDetail.value
        if (preloaded != null && preloaded.browseId == browseId && preloaded.tracks.isNotEmpty()) {
            _detailLoading.value = false
            return
        }
        viewModelScope.launch {
            _detailLoading.value = true
            _albumDetail.value = null
            val fetched = api.fetchAlbum(browseId)
            if (
                fetched != null &&
                fetched.tracks.size == 1 &&
                _routeStack.value.lastOrNull() == ResonaScreenRoute.Album(browseId)
            ) {
                _detailLoading.value = false
                if (_routeStack.value.size > 1) {
                    _routeStack.value = _routeStack.value.dropLast(1)
                }
                playTrack(fetched.tracks.first(), null)
                return@launch
            }
            _albumDetail.value = fetched
            _detailLoading.value = false
        }
    }

    private fun loadPlaylist(playlistId: String) {
        viewModelScope.launch {
            _detailLoading.value = true
            val local = config.value.localPlaylists.firstOrNull { it.id == playlistId }
            if (local != null) {
                _playlistDetail.value = local.toDetail()
                _detailLoading.value = false
                return@launch
            }
            _playlistDetail.value = null
            _playlistDetail.value = api.fetchPlaylist(playlistId)
            _detailLoading.value = false
        }
    }

    private fun loadPodcast(podcastId: String) {
        viewModelScope.launch {
            _detailLoading.value = true
            _podcastDetail.value = null
            _podcastDetail.value = api.fetchPodcast(podcastId)
            _detailLoading.value = false
        }
    }

    private fun filterSearchForExplicit(res: SearchResponseData): SearchResponseData {
        if (config.value.allowExplicit) return res
        val explicitKeys = buildSet {
            res.topTrack?.takeIf { it.isExplicit && !isCleanEditTitle(it.title) }?.let {
                add(canonicalTrackKey(it.title, it.artists))
            }
            res.tracks.filter { it.isExplicit && !isCleanEditTitle(it.title) }.forEach {
                add(canonicalTrackKey(it.title, it.artists))
            }
            res.videos.filter { it.isExplicit && !isCleanEditTitle(it.title) }.forEach {
                add(canonicalTrackKey(it.title, it.artists))
            }
        }
        fun isBlocked(t: TrackItem): Boolean {
            if (t.isExplicit) return true
            if (isCleanEditTitle(t.title)) return false
            return canonicalTrackKey(t.title, t.artists) in explicitKeys
        }
        val filteredTracks = res.tracks.filterNot(::isBlocked)
        val filteredVideos = res.videos.filterNot(::isBlocked)
        val filteredAlbums = res.albums.filterNot { it.isExplicit }
        val topTrack = res.topTrack?.takeUnless(::isBlocked) ?: filteredTracks.firstOrNull() ?: filteredVideos.firstOrNull()
        val topResult = res.topResult?.takeUnless { it.isExplicit } ?: topTrack?.let {
            MediaCardItem(
                kind = if (it.isOfficialMusic) "song" else "video",
                id = it.videoId,
                title = it.title,
                subtitle = it.artistLine(),
                thumbnailUrl = it.thumbnailUrl,
                videoId = it.videoId,
                isExplicit = false,
            )
        }
        return res.copy(
            topResult = topResult,
            topTrack = topTrack,
            tracks = filteredTracks,
            videos = filteredVideos,
            albums = filteredAlbums,
        )
    }

    // --- Search ---
    fun updateSearchQuery(q: String) {
        _searchQuery.value = q
        searchJob?.cancel()
        val clean = q.trim()
        if (clean.isEmpty()) {
            _searchSuggestions.value = emptyList()
            _searchResults.value = null
            _searchLoading.value = false
            return
        }
        searchJob = viewModelScope.launch {
            delay(220L)
            _searchLoading.value = true
            val sugJob = launch { _searchSuggestions.value = api.searchSuggestions(clean) }
            val res = filterSearchForExplicit(api.search(clean, _searchFilter.value))
            sugJob.join()
            _searchResults.value = res
            _searchLoading.value = false
        }
    }

    fun submitSearch(q: String = _searchQuery.value) {
        val clean = q.trim()
        if (clean.isEmpty()) return
        _searchQuery.value = clean
        repo.addRecentSearch(clean)
        searchJob?.cancel()
        searchJob = viewModelScope.launch {
            _searchLoading.value = true
            _searchResults.value = filterSearchForExplicit(api.search(clean, _searchFilter.value))
            _searchLoading.value = false
        }
    }

    fun selectSearchFilter(filter: SearchFilter) {
        _searchFilter.value = filter
        if (_searchQuery.value.isNotBlank()) submitSearch(_searchQuery.value)
    }

    // --- Playback Actions ---
    fun playTrack(track: TrackItem, queue: List<TrackItem>? = null) {
        player.playTrack(track, queue)
    }

    fun openCard(card: MediaCardItem) {
        when (card.kind) {
            "artist" -> (card.browseId ?: card.id).takeIf { it.isNotBlank() }?.let { navigate(ResonaScreenRoute.Artist(it)) }
            "album" -> {
                val bid = (card.browseId ?: card.id).takeIf { it.isNotBlank() } ?: return
                if (com.resona.music.model.isSingleReleaseCard(card)) {
                    val directVid = card.videoId?.takeIf { it.isNotBlank() }
                    if (directVid != null) {
                        playTrack(
                            TrackItem(
                                videoId = directVid,
                                title = card.title,
                                thumbnailUrl = card.thumbnailUrl,
                                playlistId = card.playlistId,
                                resultType = "song",
                            ),
                            null,
                        )
                        return
                    }
                    viewModelScope.launch {
                        val fetched = api.fetchAlbum(bid)
                        when {
                            fetched == null || fetched.tracks.isEmpty() -> {
                                showToast("Couldn't load \"${card.title}\"")
                            }
                            fetched.tracks.size == 1 -> {
                                playTrack(fetched.tracks.first(), null)
                            }
                            else -> {
                                _albumDetail.value = fetched
                                navigate(ResonaScreenRoute.Album(bid))
                            }
                        }
                    }
                } else {
                    navigate(ResonaScreenRoute.Album(bid))
                }
            }
            "playlist" -> (card.playlistId ?: card.browseId ?: card.id).takeIf { it.isNotBlank() }?.let { navigate(ResonaScreenRoute.Playlist(it)) }
            "podcast" -> (card.browseId ?: card.id).takeIf { it.isNotBlank() }?.let { navigate(ResonaScreenRoute.Podcast(it)) }
            else -> {
                val vid = card.videoId ?: card.id
                if (vid.isNotBlank()) {
                    playTrack(
                        TrackItem(
                            videoId = vid,
                            title = card.title,
                            artists = listOf(com.resona.music.model.ArtistRef(name = card.subtitle.substringBefore("·").trim())),
                            thumbnailUrl = card.thumbnailUrl,
                            playlistId = card.playlistId,
                            resultType = card.kind,
                        ),
                    )
                }
            }
        }
    }

    fun enqueueCard(card: MediaCardItem) {
        val vid = card.videoId ?: return
        val t = TrackItem(
            videoId = vid,
            title = card.title,
            artists = listOf(com.resona.music.model.ArtistRef(name = card.subtitle.substringBefore("·").trim())),
            thumbnailUrl = card.thumbnailUrl,
            playlistId = card.playlistId,
            resultType = card.kind,
        )
        player.appendToQueue(t)
        showToast("Added \"${t.title}\" to queue")
    }

    fun enqueueTrack(track: TrackItem) {
        val added = player.toggleQueueTrack(track)
        showToast(if (added) "Added \"${track.title}\" to queue" else "Removed \"${track.title}\" from queue")
    }

    fun loadMoreQueueRecommendations(seedTrack: TrackItem? = null) {
        core.loadMoreQueueRecommendations(seedTrack)
    }

    // --- Library & Accounts / Settings ---
    fun toggleLike(track: TrackItem) {
        val liked = repo.toggleLike(track)
        if (playback.value.activeTrack?.videoId == track.videoId) {
            ResonaMediaBridge.notifyUiChanged()
        }
        showToast(if (liked) "Added to Liked Songs" else "Removed from Liked Songs")
    }

    fun importBackup(rawJson: String) {
        viewModelScope.launch {
            repo.importBackupJson(rawJson)
                .onSuccess { showToast("Backup restored! Playlists, likes & settings loaded.") }
                .onFailure { showToast("Could not restore: invalid Resona backup file") }
        }
    }

    fun toggleSavedAlbum(album: AlbumDetailData) {
        val saved = repo.toggleSavedAlbum(
            MediaCardItem(
                kind = "album",
                id = album.browseId,
                title = album.title,
                subtitle = album.artistLine(),
                thumbnailUrl = album.thumbnailUrl,
                browseId = album.browseId,
            ),
        )
        showToast(if (saved) "Saved album to Library" else "Removed album from Library")
    }

    fun toggleFollowedArtist(artist: ArtistDetailData) {
        val following = repo.toggleFollowedArtist(
            MediaCardItem(
                kind = "artist",
                id = artist.channelId,
                title = artist.name,
                subtitle = "Artist",
                thumbnailUrl = artist.thumbnailUrl,
                browseId = artist.channelId,
            ),
        )
        showToast(if (following) "Following ${artist.name}" else "Unfollowed ${artist.name}")
    }

    fun toggleSavedPodcast(pod: PodcastDetailData) {
        val saved = repo.toggleSavedPodcast(
            MediaCardItem(
                kind = "podcast",
                id = pod.id,
                title = pod.title,
                subtitle = pod.author ?: "Podcast",
                thumbnailUrl = pod.thumbnailUrl,
                browseId = pod.id,
            ),
        )
        showToast(if (saved) "Saved podcast to Library" else "Removed podcast")
    }

    fun createPlaylist(title: String, desc: String?, initialTrack: TrackItem?) {
        val created = repo.createPlaylist(title, desc, initialTrack)
        showToast("Created playlist \"${created.title}\"")
    }

    fun addTrackToPlaylist(pl: LocalPlaylist, track: TrackItem) {
        val added = repo.addTrackToPlaylist(pl.id, track)
        showToast(if (added) "Added to \"${pl.title}\"" else "Already in \"${pl.title}\"")
    }

    fun openSheet(sheet: ActiveBottomSheet) {
        _activeSheet.value = sheet
    }

    fun closeSheet() {
        _activeSheet.value = null
    }

    fun cycleThemeDarkLight() {
        repo.updateConfig { cfg ->
            val next = if (cfg.themeMode == AppThemeMode.DARK) AppThemeMode.LIGHT else AppThemeMode.DARK
            cfg.copy(themeMode = next)
        }
    }

    fun setThemeMode(mode: AppThemeMode) = repo.updateConfig { it.copy(themeMode = mode) }
    fun setBackdropStyle(style: BackdropStyle) = repo.updateConfig { it.copy(backdrop = style) }
    fun setDynamicAccent(enabled: Boolean) {
        repo.updateConfig { it.copy(dynamicAlbumAccent = enabled) }
        extractAccentFromUrl(playback.value.activeTrack?.thumbnailUrl)
    }
    fun setAudioQuality(q: AudioQualityPref) = repo.updateConfig { it.copy(audioQuality = q) }
    fun setPrefetch(enabled: Boolean) = repo.updateConfig { it.copy(prefetchNextTrack = enabled) }
    fun setAutoplayRadio(enabled: Boolean) = repo.updateConfig { it.copy(autoplayRadio = enabled) }
    fun setAllowExplicit(enabled: Boolean) {
        repo.updateConfig { it.copy(allowExplicit = enabled) }
        if (_searchQuery.value.isNotBlank()) submitSearch(_searchQuery.value)
    }

    fun toggleDownload(track: TrackItem) {
        if (ResonaDownloads.isDownloaded(appContext, track.videoId)) {
            ResonaDownloads.removeDownload(appContext, track.videoId)
            showToast("Removed from Downloads")
            return
        }
        if (track.videoId in downloadingIds.value) return
        val notifId = 2000 + (track.videoId.hashCode() and 0x3FF)
        viewModelScope.launch {
            showToast("Downloading \"${track.title}\"...")
            ResonaNotifications.showDownloadProgress(
                appContext,
                notifId,
                "Downloading ${track.title}",
                "Preparing...",
                0,
                indeterminate = true,
            )
            val preferM4a = config.value.audioQuality == AudioQualityPref.BEST_M4A
            val stream = api.resolveAudioStream(track.videoId, preferBestM4a = preferM4a)
            if (stream == null) {
                ResonaNotifications.showDownloadComplete(
                    appContext,
                    notifId,
                    "Download failed",
                    track.title,
                    success = false,
                )
                showToast("Download failed — check connection")
                return@launch
            }
            ResonaDownloads.downloadTrack(appContext, track, stream) { done, total ->
                val pct = if (total > 0L) (done * 100L / total).toInt().coerceIn(0, 100) else 0
                val label = if (total > 0L) {
                    "${"%.1f".format(done / 1048576f)} / ${"%.1f".format(total / 1048576f)} MB ($pct%)"
                } else {
                    "${"%.1f".format(done / 1048576f)} MB"
                }
                ResonaNotifications.showDownloadProgress(
                    appContext,
                    notifId,
                    "Downloading ${track.title}",
                    label,
                    pct,
                    indeterminate = total <= 0L,
                )
            }
                .onSuccess {
                    ResonaNotifications.showDownloadComplete(
                        appContext,
                        notifId,
                        "Downloaded",
                        track.title,
                        success = true,
                    )
                    showToast("Downloaded \"${track.title}\"")
                }
                .onFailure {
                    ResonaNotifications.showDownloadComplete(
                        appContext,
                        notifId,
                        "Download failed",
                        track.title,
                        success = false,
                    )
                    showToast("Download failed")
                }
        }
    }

    fun downloadAlbum(album: AlbumDetailData) {
        if (album.tracks.isEmpty()) return
        viewModelScope.launch {
            showToast("Downloading \"${album.title}\"...")
            val preferM4a = config.value.audioQuality == AudioQualityPref.BEST_M4A
            val (okCount, failCount) = ResonaDownloads.downloadAlbum(
                context = appContext,
                albumTitle = album.title,
                tracks = album.tracks,
                resolveStream = { vid -> api.resolveAudioStream(vid, preferBestM4a = preferM4a) },
            )
            if (failCount == 0) {
                val unit = if (okCount == 1) "1 song" else "$okCount songs"
                showToast("Downloaded \"${album.title}\" ($unit)")
            } else {
                showToast("\"${album.title}\": $okCount saved, $failCount failed")
            }
        }
    }

    fun setAutoUpdate(enabled: Boolean) {
        repo.updateConfig { it.copy(autoUpdate = enabled) }
        if (enabled && ResonaUpdater.isReleaseBuild) {
            val st = ResonaUpdater.state.value
            if (st is UpdateState.Available) {
                downloadUpdate(st.info)
            }
        }
    }

    fun checkForUpdatesManual() {
        if (!ResonaUpdater.isReleaseBuild) {
            showToast("Auto-update runs on release builds only")
            return
        }
        viewModelScope.launch {
            ResonaUpdater.checkForUpdate(
                context = appContext,
                autoUpdateEnabled = config.value.autoUpdate,
                isPlaybackActive = playback.value.isPlaying,
                manualCheck = true,
            )
        }
    }

    fun downloadUpdate(info: ReleaseUpdateInfo) {
        viewModelScope.launch {
            showToast("Downloading v${info.version}...")
            ResonaUpdater.downloadUpdate(
                context = appContext,
                info = info,
                autoInstallWhenIdle = config.value.autoUpdate,
                isPlaybackActive = playback.value.isPlaying,
            ).onFailure {
                showToast("Update download failed")
            }
        }
    }

    fun installReadyUpdate() {
        val ready = ResonaUpdater.state.value as? UpdateState.ReadyToInstall ?: return
        ResonaUpdater.dismissPrompt()
        if (!ResonaUpdater.launchInstaller(appContext, ready.apkFile)) {
            showToast("Allow installs from Resona in system settings")
        }
    }

    fun dismissUpdatePrompt() {
        ResonaUpdater.dismissPrompt()
    }

    fun removeDownload(videoId: String) {
        ResonaDownloads.removeDownload(appContext, videoId)
        showToast("Removed from Downloads")
    }

    fun clearDownloads() {
        viewModelScope.launch(Dispatchers.IO) {
            ResonaDownloads.clearAll(appContext)
            withContext(Dispatchers.Main) { showToast("Downloads cleared") }
        }
    }

    fun downloadsMb(): Float = ResonaDownloads.totalSizeBytes(appContext) / (1024f * 1024f)
    fun updateProfile(name: String, handle: String = "") {
        repo.updateConfig { cfg ->
            cfg.copy(
                profile = cfg.profile.copy(
                    displayName = name.trim().ifBlank { "My Profile" },
                    handle = handle.trim(),
                ),
            )
        }
        showToast("Profile updated")
    }

    fun audioCacheMb(): Float = ResonaAudioCache.cacheSizeBytes(appContext) / (1024f * 1024f)
    fun imageCacheMb(): Float {
        val dir = File(appContext.cacheDir, "image_cache")
        val bytes = dir.walkTopDown().filter { it.isFile }.sumOf { it.length() }
        return bytes / (1024f * 1024f)
    }

    fun clearAudioCache() {
        viewModelScope.launch(Dispatchers.IO) {
            ResonaAudioCache.clearCache(appContext)
            withContext(Dispatchers.Main) { showToast("Audio cache cleared") }
        }
    }

    fun clearImageCache() {
        viewModelScope.launch(Dispatchers.IO) {
            SingletonImageLoader.get(appContext).diskCache?.clear()
            SingletonImageLoader.get(appContext).memoryCache?.clear()
            withContext(Dispatchers.Main) { showToast("Artwork cache cleared") }
        }
    }

    fun launchSystemEqualizer() {
        _activeSheet.value = ActiveBottomSheet.Equalizer
    }
}

internal fun resolveBestArtistChannelId(
    targetName: String,
    artists: List<com.resona.music.model.MediaCardItem>,
): String? {
    val normTarget = targetName.trim()
    val candidates = artists.filter { !it.browseId.isNullOrBlank() }
    if (candidates.isEmpty()) return null
    val exact = candidates.firstOrNull { it.title.trim().equals(normTarget, ignoreCase = true) }
    return (exact ?: candidates.first()).browseId
}
