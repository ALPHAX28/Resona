package com.resona.music

import android.Manifest
import android.content.pm.PackageManager
import android.os.Build
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.SystemBarStyle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import com.resona.music.model.LibraryTab
import com.resona.music.model.MainTab
import com.resona.music.model.MoodItem
import com.resona.music.player.UpdateState
import com.resona.music.ui.components.FloatingBottomDock
import com.resona.music.ui.components.LocalQueuedTrackIds
import com.resona.music.ui.components.MiniPlayerPill
import com.resona.music.ui.components.ResonaMobileTopBar
import com.resona.music.ui.components.TabletNavigationRail
import com.resona.music.ui.screens.AccountSettingsScreen
import com.resona.music.ui.screens.AlbumScreen
import com.resona.music.ui.screens.ArtistScreen
import com.resona.music.ui.screens.ExploreScreen
import com.resona.music.ui.screens.HistoryScreen
import com.resona.music.ui.screens.HomeScreen
import com.resona.music.ui.screens.LibraryScreen
import com.resona.music.ui.screens.LikedSongsScreen
import com.resona.music.ui.screens.MoodPlaylistsScreen
import com.resona.music.ui.screens.NowPlayingSheet
import com.resona.music.ui.screens.PlaylistScreen
import com.resona.music.ui.screens.PodcastScreen
import com.resona.music.ui.screens.ResonaModalHost
import com.resona.music.ui.screens.SearchOverlay
import com.resona.music.ui.theme.ResonaTheme
import com.resona.music.ui.theme.currentGlassPalette
import com.resona.music.viewmodel.ActiveBottomSheet
import com.resona.music.viewmodel.ResonaScreenRoute
import com.resona.music.viewmodel.ResonaViewModel
import kotlinx.coroutines.delay

class MainActivity : ComponentActivity() {
    private val notifLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { _ -> }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        enableEdgeToEdge(
            statusBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT),
            navigationBarStyle = SystemBarStyle.dark(android.graphics.Color.TRANSPARENT),
        )

        if (Build.VERSION.SDK_INT >= 33) {
            val granted = ContextCompat.checkSelfPermission(
                this,
                Manifest.permission.POST_NOTIFICATIONS,
            ) == PackageManager.PERMISSION_GRANTED
            if (!granted) notifLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        }

        setContent {
            val vm: ResonaViewModel = viewModel()
            val config by vm.config.collectAsStateWithLifecycle()
            val accent by vm.activeAccent.collectAsStateWithLifecycle()

            ResonaTheme(
                themeMode = config.themeMode,
                backdrop = config.backdrop,
                accent = accent,
            ) {
                val palette = currentGlassPalette()
                LaunchedEffect(palette.isDark) {
                    val style = if (palette.isDark) {
                        SystemBarStyle.dark(Color.Transparent.toArgb())
                    } else {
                        SystemBarStyle.light(Color.Transparent.toArgb(), Color.Transparent.toArgb())
                    }
                    enableEdgeToEdge(statusBarStyle = style, navigationBarStyle = style)
                }
                ResonaRootApp(vm = vm)
            }
        }
    }
}

@Composable
fun ResonaRootApp(vm: ResonaViewModel) {
    val palette = currentGlassPalette()
    val config by vm.config.collectAsStateWithLifecycle()
    val route by vm.currentRoute.collectAsStateWithLifecycle()
    val isOnline by vm.isOnline.collectAsStateWithLifecycle()
    val playback by vm.playback.collectAsStateWithLifecycle()

    val homeShelves by vm.homeShelves.collectAsStateWithLifecycle()
    val homeLoading by vm.homeLoading.collectAsStateWithLifecycle()
    val explore by vm.exploreData.collectAsStateWithLifecycle()
    val exploreLoading by vm.exploreLoading.collectAsStateWithLifecycle()
    val discoverTab by vm.discoverTab.collectAsStateWithLifecycle()
    val discoverFilter by vm.discoverFilter.collectAsStateWithLifecycle()
    val moodShelves by vm.moodShelves.collectAsStateWithLifecycle()
    val moodLoading by vm.moodLoading.collectAsStateWithLifecycle()
    val libraryTab by vm.libraryTab.collectAsStateWithLifecycle()

    val searchExpanded by vm.searchExpanded.collectAsStateWithLifecycle()
    val searchQuery by vm.searchQuery.collectAsStateWithLifecycle()
    val searchFilter by vm.searchFilter.collectAsStateWithLifecycle()
    val searchSuggestions by vm.searchSuggestions.collectAsStateWithLifecycle()
    val searchResults by vm.searchResults.collectAsStateWithLifecycle()
    val searchLoading by vm.searchLoading.collectAsStateWithLifecycle()

    val artistDetail by vm.artistDetail.collectAsStateWithLifecycle()
    val nowPlayingArtistInfo by vm.nowPlayingArtistInfo.collectAsStateWithLifecycle()
    val albumDetail by vm.albumDetail.collectAsStateWithLifecycle()
    val playlistDetail by vm.playlistDetail.collectAsStateWithLifecycle()
    val podcastDetail by vm.podcastDetail.collectAsStateWithLifecycle()
    val detailLoading by vm.detailLoading.collectAsStateWithLifecycle()

    val nowPlayingOpen by vm.nowPlayingOpen.collectAsStateWithLifecycle()
    val nowPlayingTab by vm.nowPlayingTab.collectAsStateWithLifecycle()
    val lyrics by vm.lyrics.collectAsStateWithLifecycle()
    val lyricsLoading by vm.lyricsLoading.collectAsStateWithLifecycle()
    val loadingMoreQueue by vm.loadingMoreQueue.collectAsStateWithLifecycle()
    val activeSheet by vm.activeSheet.collectAsStateWithLifecycle()
    val downloadedTracks by vm.downloadedTracks.collectAsStateWithLifecycle()
    val downloadingIds by vm.downloadingIds.collectAsStateWithLifecycle()
    val updateState by vm.updateState.collectAsStateWithLifecycle()
    val updatePromptDialog by vm.updatePromptDialog.collectAsStateWithLifecycle()
    val downloadedIds = remember(downloadedTracks) { downloadedTracks.mapTo(HashSet()) { it.videoId } }

    var toastText by remember { mutableStateOf<String?>(null) }
    LaunchedEffect(Unit) {
        vm.toastMessage.collect { msg ->
            toastText = msg
            delay(2300L)
            if (toastText == msg) toastText = null
        }
    }

    val activeMainTab = when (route) {
        ResonaScreenRoute.Home -> MainTab.HOME
        ResonaScreenRoute.Discover, is ResonaScreenRoute.MoodPlaylists -> MainTab.DISCOVER
        ResonaScreenRoute.Library -> MainTab.LIBRARY
        ResonaScreenRoute.Liked -> MainTab.LIKED
        else -> null
    }

    val topBarTitle = when (route) {
        ResonaScreenRoute.Home -> "Resona"
        ResonaScreenRoute.Discover -> "Discover"
        ResonaScreenRoute.Library -> "Library"
        ResonaScreenRoute.Liked -> "Liked"
        else -> "Resona"
    }

    val showTopFloatingBar = searchExpanded ||
        route is ResonaScreenRoute.Home ||
        route is ResonaScreenRoute.Discover ||
        route is ResonaScreenRoute.Library ||
        route is ResonaScreenRoute.Liked

    val likedVideoIds = remember(config.likedTracks) {
        config.likedTracks.mapTo(HashSet()) { it.videoId }
    }
    val currentLiked = playback.activeTrack?.videoId?.let { it in likedVideoIds } ?: false

    val activity = LocalContext.current as? android.app.Activity
    BackHandler(enabled = true) {
        if (activeSheet != null || nowPlayingOpen || searchExpanded || vm.canGoBack()) {
            vm.goBack()
        } else {
            // Keep task & UI alive smoothly in background (just like Spotify / YT Music) instead of finishing
            activity?.moveTaskToBack(true)
        }
    }

    CompositionLocalProvider(LocalQueuedTrackIds provides playback.manuallyQueuedIds) {
    BoxWithConstraints(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.canvasObsidian)
            .background(
                Brush.verticalGradient(
                    0f to palette.accent.copy(alpha = palette.ambientOpacity * 0.72f),
                    0.35f to palette.windowBg,
                    1f to palette.canvasObsidian,
                ),
            ),
    ) {
        val isExpandedTablet = maxWidth >= 700.dp
        val bottomDockClearance = if (isExpandedTablet) {
            if (playback.activeTrack != null) 96.dp else 20.dp
        } else {
            if (playback.activeTrack != null) 168.dp else 94.dp
        }

        Row(modifier = Modifier.fillMaxSize()) {
            if (isExpandedTablet) {
                TabletNavigationRail(
                    activeTab = activeMainTab,
                    searchExpanded = searchExpanded,
                    isSettingsActive = route is ResonaScreenRoute.AccountSettings,
                    onSelectTab = vm::selectMainTab,
                    onOpenSearch = vm::openSearch,
                    onOpenSettings = { vm.navigate(ResonaScreenRoute.AccountSettings) },
                )
            }

            Box(modifier = Modifier.weight(1f).fillMaxSize()) {
                Column(modifier = Modifier.fillMaxSize().statusBarsPadding()) {
                    if (showTopFloatingBar) {
                        ResonaMobileTopBar(
                            sectionTitle = topBarTitle,
                            isDark = palette.isDark,
                            isOnline = isOnline,
                            profileInitials = config.profile.displayName,
                            searchExpanded = searchExpanded,
                            searchQuery = searchQuery,
                            onOpenSearch = vm::openSearch,
                            onCloseSearch = vm::closeSearch,
                            onSearchQueryChange = vm::updateSearchQuery,
                            onSearchSubmit = { vm.submitSearch() },
                            onToggleTheme = vm::cycleThemeDarkLight,
                            onOpenAccount = { vm.navigate(ResonaScreenRoute.AccountSettings) },
                        )
                    }

                    Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
                        fun routeTabIndex(r: ResonaScreenRoute): Int? = when (r) {
                            ResonaScreenRoute.Home -> 0
                            ResonaScreenRoute.Discover -> 1
                            ResonaScreenRoute.Library -> 2
                            ResonaScreenRoute.Liked -> 3
                            else -> null
                        }
                        AnimatedContent(
                            targetState = route,
                            transitionSpec = {
                                val fromTab = routeTabIndex(initialState)
                                val toTab = routeTabIndex(targetState)
                                if (fromTab != null && toTab != null && fromTab != toTab) {
                                    val forward = toTab > fromTab
                                    (slideInHorizontally(
                                        animationSpec = spring(dampingRatio = 0.85f, stiffness = Spring.StiffnessMediumLow),
                                        initialOffsetX = { if (forward) it / 5 else -it / 5 },
                                    ) + fadeIn(tween(240)) + scaleIn(initialScale = 0.97f, animationSpec = tween(240)))
                                        .togetherWith(
                                            slideOutHorizontally(
                                                animationSpec = tween(190),
                                                targetOffsetX = { if (forward) -it / 6 else it / 6 },
                                            ) + fadeOut(tween(170)),
                                        )
                                } else {
                                    (fadeIn(tween(220)) + scaleIn(initialScale = 0.97f, animationSpec = tween(220)))
                                        .togetherWith(fadeOut(tween(150)))
                                }
                            },
                            label = "routeTransition",
                            modifier = Modifier.fillMaxSize(),
                        ) { targetRoute ->
                            when (targetRoute) {
                                ResonaScreenRoute.Home -> HomeScreen(
                                    shelves = homeShelves,
                                    recentlyPlayed = config.recentlyPlayed,
                                    isLoading = homeLoading,
                                    activeVideoId = playback.activeTrack?.videoId,
                                    isBuffering = playback.isLoadingOrBuffering,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onRetryHome = { vm.loadHome(force = true) },
                                    onPlayTrack = vm::playTrack,
                                    onEnqueueTrack = vm::enqueueTrack,
                                    onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                    onOpenCard = vm::openCard,
                                    onEnqueueCard = vm::enqueueCard,
                                    onQuickMoodSearch = { mood ->
                                        vm.openMood(mood)
                                    },
                                    onViewAllRecent = {
                                        vm.selectLibraryTab(LibraryTab.RECENT)
                                        vm.selectMainTab(MainTab.LIBRARY)
                                    },
                                )

                                ResonaScreenRoute.History -> HistoryScreen(
                                    recentTracks = config.recentlyPlayed,
                                    activeVideoId = playback.activeTrack?.videoId,
                                    isBuffering = playback.isLoadingOrBuffering,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onBack = { vm.goBack() },
                                    onPlayTrack = vm::playTrack,
                                    onEnqueueTrack = vm::enqueueTrack,
                                    onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                    onClearHistory = {
                                        vm.repo.clearRecentlyPlayed()
                                        vm.showToast("Listening history cleared")
                                    },
                                )

                                ResonaScreenRoute.Discover -> ExploreScreen(
                                    explore = explore,
                                    selectedTab = discoverTab,
                                    filterText = discoverFilter,
                                    isLoading = exploreLoading,
                                    isCompactWidth = !isExpandedTablet,
                                    activeVideoId = playback.activeTrack?.videoId,
                                    isBuffering = playback.isLoadingOrBuffering,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onSelectTab = vm::selectDiscoverTab,
                                    onFilterChange = vm::updateDiscoverFilter,
                                    onOpenMood = { m: MoodItem ->
                                        vm.navigate(ResonaScreenRoute.MoodPlaylists(m.title, m.params))
                                    },
                                    onPlayTrack = vm::playTrack,
                                    onEnqueueTrack = vm::enqueueTrack,
                                    onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                    onOpenCard = vm::openCard,
                                )

                                is ResonaScreenRoute.MoodPlaylists -> MoodPlaylistsScreen(
                                    title = targetRoute.title,
                                    shelves = moodShelves,
                                    isLoading = moodLoading,
                                    isCompactWidth = !isExpandedTablet,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onBack = { vm.goBack() },
                                    onOpenCard = vm::openCard,
                                    activeVideoId = playback.activeTrack?.videoId,
                                    isBuffering = playback.isLoadingOrBuffering,
                                    onPlayTrack = vm::playTrack,
                                    onEnqueueTrack = vm::enqueueTrack,
                                    onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                )

                                ResonaScreenRoute.Library -> LibraryScreen(
                                    config = config,
                                    selectedTab = libraryTab,
                                    isCompactWidth = !isExpandedTablet,
                                    activeVideoId = playback.activeTrack?.videoId,
                                    isBuffering = playback.isLoadingOrBuffering,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onSelectTab = vm::selectLibraryTab,
                                    onOpenNewPlaylist = { vm.openSheet(ActiveBottomSheet.CreatePlaylist(null)) },
                                    onOpenLiked = { vm.selectMainTab(MainTab.LIKED) },
                                    onPlayTrack = vm::playTrack,
                                    onEnqueueTrack = vm::enqueueTrack,
                                    onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                    onOpenCard = vm::openCard,
                                    onClearRecent = {
                                        vm.repo.clearRecentlyPlayed()
                                        vm.showToast("Playback history cleared")
                                    },
                                    downloadedTracks = downloadedTracks,
                                    onRemoveDownload = vm::removeDownload,
                                    onClearDownloads = vm::clearDownloads,
                                )

                                ResonaScreenRoute.Liked -> LikedSongsScreen(
                                    likedTracks = config.likedTracks,
                                    activeVideoId = playback.activeTrack?.videoId,
                                    isBuffering = playback.isLoadingOrBuffering,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onPlayTrack = vm::playTrack,
                                    onEnqueueTrack = vm::enqueueTrack,
                                    onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                )

                                is ResonaScreenRoute.Artist -> ArtistScreen(
                                    artist = artistDetail,
                                    isLoading = detailLoading,
                                    isFollowed = artistDetail?.let { vm.repo.isArtistFollowed(it.channelId) } ?: false,
                                    activeVideoId = playback.activeTrack?.videoId,
                                    isBuffering = playback.isLoadingOrBuffering,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onBack = { vm.goBack() },
                                    onToggleFollow = vm::toggleFollowedArtist,
                                    onPlayTrack = vm::playTrack,
                                    onEnqueueTrack = vm::enqueueTrack,
                                    onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                    onOpenCard = vm::openCard,
                                )

                                is ResonaScreenRoute.Album -> AlbumScreen(
                                    album = albumDetail,
                                    isLoading = detailLoading,
                                    isSaved = albumDetail?.let { vm.repo.isAlbumSaved(it.browseId) } ?: false,
                                    activeVideoId = playback.activeTrack?.videoId,
                                    isBuffering = playback.isLoadingOrBuffering,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onBack = { vm.goBack() },
                                    onToggleSave = vm::toggleSavedAlbum,
                                    onDownloadAlbum = vm::downloadAlbum,
                                    onOpenArtist = { id -> vm.navigate(ResonaScreenRoute.Artist(id)) },
                                    onPlayTrack = vm::playTrack,
                                    onEnqueueTrack = vm::enqueueTrack,
                                    onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                )

                                is ResonaScreenRoute.Playlist -> PlaylistScreen(
                                    playlist = playlistDetail,
                                    isLoading = detailLoading,
                                    activeVideoId = playback.activeTrack?.videoId,
                                    isBuffering = playback.isLoadingOrBuffering,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onBack = { vm.goBack() },
                                    onDeleteLocalPlaylist = { plId ->
                                        vm.repo.deletePlaylist(plId)
                                        vm.showToast("Playlist deleted")
                                        vm.goBack()
                                    },
                                    onRemoveLocalTrack = { plId, vid ->
                                        vm.repo.removeTrackFromPlaylist(plId, vid)
                                        vm.showToast("Track removed from playlist")
                                    },
                                    onPlayTrack = vm::playTrack,
                                    onEnqueueTrack = vm::enqueueTrack,
                                    onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                )

                                is ResonaScreenRoute.Podcast -> PodcastScreen(
                                    podcast = podcastDetail,
                                    isLoading = detailLoading,
                                    isSaved = podcastDetail?.let { vm.repo.isPodcastSaved(it.id) } ?: false,
                                    episodeProgress = config.episodeProgressSeconds,
                                    networkMonitor = vm.network,
                                    bottomPadding = bottomDockClearance,
                                    onBack = { vm.goBack() },
                                    onToggleSave = vm::toggleSavedPodcast,
                                    onPlayEpisode = { track, eps -> vm.playTrack(track, eps) },
                                    onEnqueueEpisode = vm::enqueueTrack,
                                )

                                ResonaScreenRoute.AccountSettings -> AccountSettingsScreen(
                                    config = config,
                                    audioCacheMb = vm.audioCacheMb(),
                                    imageCacheMb = vm.imageCacheMb(),
                                    bottomPadding = bottomDockClearance,
                                    onBack = { vm.goBack() },
                                    onOpenLibrary = { vm.selectMainTab(MainTab.LIBRARY) },
                                    onUpdateProfile = vm::updateProfile,
                                    onClearRecent = {
                                        vm.repo.clearRecentlyPlayed()
                                        vm.showToast("Recently played history cleared")
                                    },
                                    onSetThemeMode = vm::setThemeMode,
                                    onSetBackdrop = vm::setBackdropStyle,
                                    onSetDynamicAccent = vm::setDynamicAccent,
                                    onSetAudioQuality = vm::setAudioQuality,
                                    onSetPrefetch = vm::setPrefetch,
                                    onSetAutoplayRadio = vm::setAutoplayRadio,
                                    onSetAllowExplicit = vm::setAllowExplicit,
                                    onOpenEqualizer = vm::launchSystemEqualizer,
                                    onOpenSleepTimer = { vm.openSheet(ActiveBottomSheet.SleepTimer) },
                                    onExportJson = vm.repo::exportBackupJson,
                                    onImportJson = vm::importBackup,
                                    onShowToast = vm::showToast,
                                    onClearAudioCache = vm::clearAudioCache,
                                    onClearImageCache = vm::clearImageCache,
                                    downloadsMb = vm.downloadsMb(),
                                    downloadsCount = downloadedTracks.size,
                                    onClearDownloads = vm::clearDownloads,
                                    updateState = updateState,
                                    onSetAutoUpdate = vm::setAutoUpdate,
                                    onCheckUpdates = vm::checkForUpdatesManual,
                                    onDownloadUpdate = vm::downloadUpdate,
                                    onInstallUpdate = vm::installReadyUpdate,
                                )
                            }
                        }

                        // Top-Anchored Search Overlay directly below ResonaMobileTopBar
                        androidx.compose.animation.AnimatedVisibility(
                            visible = searchExpanded,
                            enter = fadeIn(tween(170)),
                            exit = fadeOut(tween(130)),
                        ) {
                            SearchOverlay(
                                query = searchQuery,
                                recentSearches = config.recentSearches,
                                suggestions = searchSuggestions,
                                activeFilter = searchFilter,
                                results = searchResults,
                                isLoading = searchLoading,
                                activeVideoId = playback.activeTrack?.videoId,
                                isBuffering = playback.isLoadingOrBuffering,
                                networkMonitor = vm.network,
                                bottomPadding = 24.dp,
                                onSelectRecent = { term -> vm.submitSearch(term) },
                                onRemoveRecent = vm.repo::removeRecentSearch,
                                onClearAllRecent = vm.repo::clearRecentSearches,
                                onSelectSuggestion = { sug -> vm.submitSearch(sug) },
                                onSelectFilter = vm::selectSearchFilter,
                                onQuickJumpTab = { tab, libTab ->
                                    libTab?.let(vm::selectLibraryTab)
                                    vm.selectMainTab(tab)
                                },
                                onQuickJumpNowPlaying = {
                                    vm.closeSearch()
                                    vm.openNowPlaying()
                                },
                                onPlayTrack = { t, q ->
                                    vm.closeSearch()
                                    vm.playTrack(t, q)
                                },
                                onEnqueueTrack = vm::enqueueTrack,
                                onTrackMore = { vm.openSheet(ActiveBottomSheet.TrackActions(it)) },
                                onOpenCard = vm::openCard,
                                onOpenMood = { mood -> vm.openMood(mood) },
                            )
                        }
                    }
                }

                // Bottom Chrome: Pure 4-tab Navigation + Mini-Player (hidden when top search is active)
                if (!isExpandedTablet) {
                    FloatingBottomDock(
                        activeTab = activeMainTab,
                        searchExpanded = searchExpanded,
                        playback = playback,
                        isLiked = currentLiked,
                        isOnline = isOnline,
                        networkMonitor = vm.network,
                        onSelectTab = vm::selectMainTab,
                        onTogglePlayPause = vm.player::togglePlayPause,
                        onSkipNext = vm.player::skipNext,
                        onToggleLike = { playback.activeTrack?.let(vm::toggleLike) },
                        onExpandNowPlaying = { vm.openNowPlaying() },
                        modifier = Modifier.align(Alignment.BottomCenter),
                    )
                } else if (playback.activeTrack != null && !searchExpanded) {
                    val active = playback.activeTrack
                    if (active != null) {
                        Box(
                            modifier = Modifier
                                .align(Alignment.BottomCenter)
                                .padding(horizontal = 32.dp, vertical = 14.dp),
                        ) {
                            MiniPlayerPill(
                                track = active,
                                playback = playback,
                                isLiked = currentLiked,
                                networkMonitor = vm.network,
                                onExpand = { vm.openNowPlaying() },
                                onTogglePlayPause = vm.player::togglePlayPause,
                                onSkipNext = vm.player::skipNext,
                                onToggleLike = { vm.toggleLike(active) },
                            )
                        }
                    }
                }
            }
        }

        // Full Now Playing Stage
        AnimatedVisibility(
            visible = nowPlayingOpen,
            enter = slideInVertically(
                initialOffsetY = { it },
                animationSpec = spring(dampingRatio = 0.86f, stiffness = Spring.StiffnessMediumLow),
            ) + fadeIn(tween(200)),
            exit = slideOutVertically(
                targetOffsetY = { it },
                animationSpec = spring(dampingRatio = 0.9f, stiffness = Spring.StiffnessMedium),
            ) + fadeOut(tween(180)),
        ) {
            NowPlayingSheet(
                playback = playback,
                activeTab = nowPlayingTab,
                isLiked = currentLiked,
                lyrics = lyrics,
                lyricsLoading = lyricsLoading,
                artistInfo = nowPlayingArtistInfo,
                loadingMoreQueue = loadingMoreQueue,
                isTabletDualPane = isExpandedTablet,
                networkMonitor = vm.network,
                onCollapse = vm::collapseNowPlaying,
                onSelectTab = vm::selectNowPlayingTab,
                onTogglePlayPause = vm.player::togglePlayPause,
                onSkipPrevious = vm.player::skipPrevious,
                onSkipNext = vm.player::skipNext,
                onSeekTo = vm.player::seekTo,
                onToggleShuffle = vm.player::toggleShuffle,
                onCycleRepeat = vm.player::toggleRepeatMode,
                onToggleLike = { playback.activeTrack?.let(vm::toggleLike) },
                onOpenAddPlaylist = { playback.activeTrack?.let { vm.openSheet(ActiveBottomSheet.AddToPlaylist(it)) } },
                onOpenSongInfo = { playback.activeTrack?.let { vm.openSheet(ActiveBottomSheet.SongInfo(it)) } },
                onOpenEqualizer = vm::launchSystemEqualizer,
                onOpenSleepTimer = { vm.openSheet(ActiveBottomSheet.SleepTimer) },
                onRetryLyrics = vm::retryLyricsLookup,
                onOpenArtistPage = { id -> vm.navigate(ResonaScreenRoute.Artist(id)) },
                onOpenArtistRef = vm::openArtist,
                onPlayQueueIndex = vm.player::playFromQueueIndex,
                onMoveQueueItem = vm.player::reorderQueue,
                onRemoveQueueItem = vm.player::removeFromQueue,
                onLoadMoreRecommendations = { vm.loadMoreQueueRecommendations() },
            )
        }

        // Bottom Sheets & Dialogs
        ResonaModalHost(
            sheet = activeSheet,
            localPlaylists = config.localPlaylists,
            isLiked = vm.repo::isLiked,
            playback = playback,
            nowPlayingArtistInfo = nowPlayingArtistInfo,
            networkMonitor = vm.network,
            onDismiss = vm::closeSheet,
            onSwitchSheet = vm::openSheet,
            onPlayTrack = { t -> vm.playTrack(t) },
            onEnqueueTrack = vm::enqueueTrack,
            onToggleLike = vm::toggleLike,
            onOpenArtist = { id -> vm.navigate(ResonaScreenRoute.Artist(id)) },
            onOpenArtistRef = vm::openArtist,
            onOpenAlbum = { id -> vm.navigate(ResonaScreenRoute.Album(id)) },
            onAddToPlaylist = vm::addTrackToPlaylist,
            onCreatePlaylist = vm::createPlaylist,
            onSetSleepTimer = vm.player::setSleepTimerMinutes,
            downloadedIds = downloadedIds,
            downloadingIds = downloadingIds,
            onToggleDownload = vm::toggleDownload,
            onFetchArtistPreview = vm::fetchArtistPreview,
        )

        // Update Ready Prompt (shown when Auto-Update downloads during playback or manual download finishes)
        val readyState = updateState as? UpdateState.ReadyToInstall
        if (updatePromptDialog && readyState != null) {
            AlertDialog(
                onDismissRequest = vm::dismissUpdatePrompt,
                containerColor = palette.sheetBg,
                title = {
                    Text(
                        "Update Ready: v${readyState.info.version}",
                        color = palette.textPrimary,
                        fontWeight = FontWeight.Bold,
                    )
                },
                text = {
                    Text(
                        if (playback.isPlaying) {
                            "A new version is downloaded. Install and restart now? Playback will pause."
                        } else {
                            "A new version is ready to install and restart."
                        },
                        color = palette.textMuted,
                    )
                },
                confirmButton = {
                    TextButton(onClick = vm::installReadyUpdate) {
                        Text("Install & Restart", fontWeight = FontWeight.Bold)
                    }
                },
                dismissButton = {
                    TextButton(onClick = vm::dismissUpdatePrompt) {
                        Text("Later", color = palette.textMuted)
                    }
                },
            )
        }

        // Floating Toast Feedback Pill
        AnimatedVisibility(
            visible = toastText != null,
            enter = fadeIn() + slideInVertically { -it / 2 },
            exit = fadeOut(),
            modifier = Modifier
                .align(Alignment.TopCenter)
                .statusBarsPadding()
                .padding(top = 66.dp),
        ) {
            Box(
                modifier = Modifier
                    .clip(CircleShape)
                    .background(palette.dockBg)
                    .border(0.8.dp, palette.specularBorder, CircleShape)
                    .padding(horizontal = 16.dp, vertical = 9.dp),
            ) {
                Text(
                    text = toastText.orEmpty(),
                    color = palette.textPrimary,
                    fontSize = 12.5.sp,
                    fontWeight = FontWeight.SemiBold,
                )
            }
        }
    }
    }
}
