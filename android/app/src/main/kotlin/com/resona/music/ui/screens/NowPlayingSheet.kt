package com.resona.music.ui.screens

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.ArrowDownward
import androidx.compose.material.icons.rounded.ArrowUpward
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.KeyboardArrowDown
import androidx.compose.material.icons.rounded.Lyrics
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.OpenInFull
import androidx.compose.material.icons.rounded.Repeat
import androidx.compose.material.icons.rounded.RepeatOne
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material.icons.rounded.SkipPrevious
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withLink
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.ArtistDetailData
import com.resona.music.model.ArtistRef
import com.resona.music.model.LyricsData
import com.resona.music.model.NowPlayingTab
import com.resona.music.model.PlaybackUiState
import com.resona.music.model.RepeatMode
import com.resona.music.model.TrackItem
import com.resona.music.model.formatDurationMs
import com.resona.music.model.stripPlayStatsText
import com.resona.music.player.ResonaAudioDsp
import com.resona.music.ui.components.AnimatedLikeHeartButton
import com.resona.music.ui.components.FrostedPillButton
import com.resona.music.ui.components.GlassCard
import com.resona.music.ui.components.MarqueeTitleText
import com.resona.music.ui.components.PlayBufferOrbButton
import com.resona.music.ui.components.ResonaArtwork
import com.resona.music.ui.components.SegmentedGlassTabs
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette

/**
 * Flagship Mobile Now Playing Experience:
 * - Rich cover-art ambient gradient washing smoothly into deep obsidian
 * - Cohesive vertical proportions (zero awkward empty gaps & zero right-edge button clipping)
 * - Spotify-inspired interactive Live Lyrics Peek card right on Player + Full-Screen Synced Lyrics
 * - Reorderable Infinite Queue + complete Song/Audio & Artist Info pane
 */
@Composable
fun NowPlayingSheet(
    playback: PlaybackUiState,
    activeTab: NowPlayingTab,
    isLiked: Boolean,
    lyrics: LyricsData?,
    lyricsLoading: Boolean = false,
    artistInfo: ArtistDetailData?,
    loadingMoreQueue: Boolean,
    isTabletDualPane: Boolean,
    networkMonitor: NetworkMonitor,
    onCollapse: () -> Unit,
    onSelectTab: (NowPlayingTab) -> Unit,
    onTogglePlayPause: () -> Unit,
    onSkipPrevious: () -> Unit,
    onSkipNext: () -> Unit,
    onSeekTo: (Long) -> Unit,
    onToggleShuffle: () -> Unit,
    onCycleRepeat: () -> Unit,
    onToggleLike: () -> Unit,
    onOpenAddPlaylist: () -> Unit,
    onOpenSongInfo: () -> Unit,
    onOpenEqualizer: () -> Unit,
    onOpenSleepTimer: () -> Unit,
    onOpenArtistPage: (String) -> Unit,
    onOpenArtistRef: (ArtistRef) -> Unit = { ref -> ref.id?.let(onOpenArtistPage) },
    onRetryLyrics: () -> Unit = {},
    onPlayQueueIndex: (Int) -> Unit,
    onMoveQueueItem: (Int, Int) -> Unit,
    onRemoveQueueItem: (Int) -> Unit,
    onLoadMoreRecommendations: () -> Unit,
) {
    val palette = currentGlassPalette()
    val track = playback.activeTrack

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.canvasObsidian)
            .background(
                Brush.verticalGradient(
                    0f to palette.accent.copy(alpha = (palette.ambientOpacity * 1.45f).coerceAtMost(0.65f)),
                    0.45f to palette.windowBg.copy(alpha = 0.94f),
                    1f to palette.canvasObsidian,
                ),
            )
            .statusBarsPadding()
            .navigationBarsPadding()
            .pointerInput(Unit) {
                detectVerticalDragGestures { _, dragAmount ->
                    if (dragAmount > 44f) onCollapse()
                }
            },
    ) {
        if (track == null) {
            Column(
                modifier = Modifier.fillMaxSize().padding(24.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.Center,
            ) {
                Text("Nothing playing right now", color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                Spacer(modifier = Modifier.height(12.dp))
                FrostedPillButton(text = "Back to Music", primary = true, onClick = onCollapse)
            }
            return
        }

        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 18.dp, vertical = 8.dp),
        ) {
            val tabs = if (isTabletDualPane) {
                listOf(NowPlayingTab.LYRICS, NowPlayingTab.QUEUE)
            } else {
                listOf(NowPlayingTab.PLAYER, NowPlayingTab.LYRICS, NowPlayingTab.QUEUE)
            }
            val resolvedTab = when {
                isTabletDualPane && activeTab == NowPlayingTab.PLAYER -> NowPlayingTab.LYRICS
                activeTab == NowPlayingTab.ARTIST -> if (isTabletDualPane) NowPlayingTab.LYRICS else NowPlayingTab.PLAYER
                else -> activeTab
            }

            // Top Chrome Bar: Down chevron + Equal-width 4-tab capsule + Song Options orb
            Row(
                modifier = Modifier.fillMaxWidth(),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(8.dp),
            ) {
                Box(
                    modifier = Modifier
                        .size(38.dp)
                        .clip(CircleShape)
                        .background(palette.pillBg)
                        .border(0.8.dp, palette.subtleBorder, CircleShape)
                        .clickable(onClick = onCollapse),
                    contentAlignment = Alignment.Center,
                ) {
                    Icon(
                        imageVector = Icons.Rounded.KeyboardArrowDown,
                        contentDescription = "Collapse",
                        tint = palette.textPrimary,
                    )
                }

                SegmentedGlassTabs(
                    labels = tabs.map { it.label },
                    selectedIndex = tabs.indexOf(resolvedTab).coerceAtLeast(0),
                    onSelect = { idx -> onSelectTab(tabs[idx]) },
                    scrollable = false,
                    modifier = Modifier.weight(1f),
                )

                // Symmetry balance spacer matching left collapse button
                Spacer(modifier = Modifier.size(38.dp))
            }

            Spacer(modifier = Modifier.height(10.dp))

            if (isTabletDualPane) {
                Row(
                    modifier = Modifier.fillMaxSize(),
                    horizontalArrangement = Arrangement.spacedBy(24.dp),
                ) {
                    PlayerMainStagePane(
                        track = track,
                        playback = playback,
                        isLiked = isLiked,
                        lyrics = lyrics,
                        networkMonitor = networkMonitor,
                        onTogglePlayPause = onTogglePlayPause,
                        onSkipPrevious = onSkipPrevious,
                        onSkipNext = onSkipNext,
                        onSeekTo = onSeekTo,
                        onToggleShuffle = onToggleShuffle,
                        onCycleRepeat = onCycleRepeat,
                        onToggleLike = onToggleLike,
                        onOpenAddPlaylist = onOpenAddPlaylist,
                        onOpenLyrics = { onSelectTab(NowPlayingTab.LYRICS) },
                        onOpenInfoTab = onOpenSongInfo,
                        onOpenEqualizer = onOpenEqualizer,
                        onOpenSleepTimer = onOpenSleepTimer,
                        onOpenArtistPage = onOpenArtistPage,
                        onOpenArtistRef = onOpenArtistRef,
                        modifier = Modifier.weight(0.48f).fillMaxHeight(),
                    )
                    GlassCard(
                        modifier = Modifier.weight(0.52f).fillMaxHeight(),
                        shape = RoundedCornerShape(24.dp),
                    ) {
                        when (resolvedTab) {
                            NowPlayingTab.LYRICS -> SyncedLyricsPane(
                                lyrics = lyrics,
                                lyricsLoading = lyricsLoading,
                                positionMs = playback.positionMs,
                                durationMs = playback.durationMs,
                                onSeekTo = onSeekTo,
                                onRetryLyrics = onRetryLyrics,
                            )
                            else -> InfiniteQueuePane(
                                playback = playback,
                                loadingMore = loadingMoreQueue,
                                networkMonitor = networkMonitor,
                                onPlayIndex = onPlayQueueIndex,
                                onMoveItem = onMoveQueueItem,
                                onRemoveItem = onRemoveQueueItem,
                                onLoadMoreRecommendations = onLoadMoreRecommendations,
                            )
                        }
                    }
                }
            } else {
                    AnimatedContent(
                    targetState = resolvedTab,
                    transitionSpec = {
                        val forward = targetState.ordinal >= initialState.ordinal
                        (fadeIn(tween(220)) + androidx.compose.animation.slideInHorizontally(
                            animationSpec = spring(dampingRatio = 0.85f, stiffness = Spring.StiffnessMediumLow),
                            initialOffsetX = { if (forward) it / 6 else -it / 6 },
                        )).togetherWith(
                            fadeOut(tween(140)) + androidx.compose.animation.slideOutHorizontally(
                                targetOffsetX = { if (forward) -it / 8 else it / 8 },
                            ),
                        )
                    },
                    label = "nowPlayingMobileTab",
                    modifier = Modifier.fillMaxSize(),
                ) { tab ->
                    when (tab) {
                        NowPlayingTab.PLAYER -> PlayerMainStagePane(
                            track = track,
                            playback = playback,
                            isLiked = isLiked,
                            lyrics = lyrics,
                            networkMonitor = networkMonitor,
                            onTogglePlayPause = onTogglePlayPause,
                            onSkipPrevious = onSkipPrevious,
                            onSkipNext = onSkipNext,
                            onSeekTo = onSeekTo,
                            onToggleShuffle = onToggleShuffle,
                            onCycleRepeat = onCycleRepeat,
                            onToggleLike = onToggleLike,
                            onOpenAddPlaylist = onOpenAddPlaylist,
                            onOpenLyrics = { onSelectTab(NowPlayingTab.LYRICS) },
                            onOpenInfoTab = onOpenSongInfo,
                            onOpenEqualizer = onOpenEqualizer,
                            onOpenSleepTimer = onOpenSleepTimer,
                            onOpenArtistPage = onOpenArtistPage,
                            onOpenArtistRef = onOpenArtistRef,
                            modifier = Modifier.fillMaxSize(),
                        )

                        NowPlayingTab.LYRICS -> Column(modifier = Modifier.fillMaxSize()) {
                            GlassCard(
                                modifier = Modifier.weight(1f).fillMaxWidth(),
                                shape = RoundedCornerShape(24.dp),
                            ) {
                                SyncedLyricsPane(
                                    lyrics = lyrics,
                                    lyricsLoading = lyricsLoading,
                                    positionMs = playback.positionMs,
                                    durationMs = playback.durationMs,
                                    onSeekTo = onSeekTo,
                                    onRetryLyrics = onRetryLyrics,
                                )
                            }
                            Spacer(modifier = Modifier.height(10.dp))
                            CompactTrackStrip(
                                track = track,
                                playback = playback,
                                networkMonitor = networkMonitor,
                                onTogglePlayPause = onTogglePlayPause,
                                onSeekTo = onSeekTo,
                                onOpenPlayer = { onSelectTab(NowPlayingTab.PLAYER) },
                            )
                        }

                        NowPlayingTab.QUEUE -> Column(modifier = Modifier.fillMaxSize()) {
                            GlassCard(
                                modifier = Modifier.weight(1f).fillMaxWidth(),
                                shape = RoundedCornerShape(24.dp),
                            ) {
                                InfiniteQueuePane(
                                    playback = playback,
                                    loadingMore = loadingMoreQueue,
                                    networkMonitor = networkMonitor,
                                    onPlayIndex = onPlayQueueIndex,
                                    onMoveItem = onMoveQueueItem,
                                    onRemoveItem = onRemoveQueueItem,
                                    onLoadMoreRecommendations = onLoadMoreRecommendations,
                                )
                            }
                            Spacer(modifier = Modifier.height(10.dp))
                            CompactTrackStrip(
                                track = track,
                                playback = playback,
                                networkMonitor = networkMonitor,
                                onTogglePlayPause = onTogglePlayPause,
                                onSeekTo = onSeekTo,
                                onOpenPlayer = { onSelectTab(NowPlayingTab.PLAYER) },
                            )
                        }

                        NowPlayingTab.ARTIST -> Unit
                    }
                }
            }
        }
    }
}

@Composable
private fun PlayerMainStagePane(
    track: TrackItem,
    playback: PlaybackUiState,
    isLiked: Boolean,
    lyrics: LyricsData?,
    networkMonitor: NetworkMonitor,
    onTogglePlayPause: () -> Unit,
    onSkipPrevious: () -> Unit,
    onSkipNext: () -> Unit,
    onSeekTo: (Long) -> Unit,
    onToggleShuffle: () -> Unit,
    onCycleRepeat: () -> Unit,
    onToggleLike: () -> Unit,
    onOpenAddPlaylist: () -> Unit,
    onOpenLyrics: () -> Unit,
    onOpenInfoTab: () -> Unit,
    onOpenEqualizer: () -> Unit,
    onOpenSleepTimer: () -> Unit,
    onOpenArtistPage: (String) -> Unit,
    onOpenArtistRef: (ArtistRef) -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    var scrubbing by remember { mutableStateOf(false) }
    var scrubFraction by remember { mutableFloatStateOf(0f) }

    val durMs = playback.durationMs.coerceAtLeast(1L)
    val liveFraction = (playback.positionMs.toFloat() / durMs.toFloat()).coerceIn(0f, 1f)
    val shownFraction = if (scrubbing) scrubFraction else liveFraction
    val shownPosMs = if (scrubbing) (scrubFraction * durMs).toLong() else playback.positionMs

    val artScale by animateFloatAsState(
        targetValue = if (playback.isPlaying) 1f else 0.94f,
        animationSpec = spring(dampingRatio = 0.72f, stiffness = Spring.StiffnessLow),
        label = "coverBreath",
    )

    BoxWithConstraints(modifier = modifier) {
        val minViewportHeight = maxHeight
        val compactViewport = minViewportHeight < 540.dp
        val maxArtSize = (minViewportHeight - 306.dp).coerceIn(204.dp, 362.dp)
        Column(
            modifier = if (compactViewport) {
                Modifier
                    .fillMaxWidth()
                    .heightIn(min = minViewportHeight)
                    .verticalScroll(rememberScrollState())
                    .padding(top = 6.dp, bottom = 10.dp)
            } else {
                Modifier
                    .fillMaxSize()
                    .padding(top = 6.dp, bottom = 10.dp)
            },
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Top,
        ) {
            if (!compactViewport) {
                Spacer(modifier = Modifier.weight(0.08f))
            }

            // 1. Centerpiece Expressive Artwork with soft shadow
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 8.dp),
                contentAlignment = Alignment.Center,
            ) {
                ResonaArtwork(
                    url = track.thumbnailUrl,
                    contentDescription = track.title,
                    cornerRadius = 24.dp,
                    networkMonitor = networkMonitor,
                    targetSizePx = 720,
                    modifier = Modifier
                        .scale(artScale)
                        .sizeIn(maxWidth = maxArtSize, maxHeight = maxArtSize)
                        .fillMaxWidth()
                        .aspectRatio(1f)
                        .shadow(22.dp, RoundedCornerShape(24.dp), ambientColor = palette.accent.copy(alpha = 0.4f)),
                )
            }

            if (compactViewport) {
                Spacer(modifier = Modifier.height(16.dp))
            } else {
                Spacer(modifier = Modifier.weight(0.16f))
            }

            // Unified Core Control Deck (Identity + Seekbar + Transport kept tightly paired)
            Column(
                modifier = Modifier.fillMaxWidth(),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                // 2. Song Identity + Like + Playlist Shortcut
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(4.dp),
                ) {
            Column(
                modifier = Modifier
                    .weight(1f)
                    .padding(end = 6.dp),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                MarqueeTitleText(
                    text = track.title,
                    style = TextStyle(fontSize = 21.sp, fontWeight = FontWeight.ExtraBold),
                    color = palette.textPrimary,
                    modifier = Modifier.fillMaxWidth(),
                )
                val clickableArtists = remember(track.videoId, track.artists) {
                    track.artists.mapNotNull { art ->
                        val cleaned = stripPlayStatsText(art.name).trim()
                        if (cleaned.isBlank()) null else art.copy(name = cleaned)
                    }
                }
                if (clickableArtists.isNotEmpty()) {
                    val artistStyled = buildAnnotatedString {
                        clickableArtists.forEachIndexed { index, art ->
                            if (index > 0) append(", ")
                            withLink(
                                LinkAnnotation.Clickable(
                                    tag = "artist_$index",
                                    styles = TextLinkStyles(
                                        style = SpanStyle(color = palette.textMuted),
                                        pressedStyle = SpanStyle(
                                            color = palette.textPrimary,
                                            textDecoration = TextDecoration.Underline,
                                        ),
                                    ),
                                    linkInteractionListener = { onOpenArtistRef(art) },
                                ),
                            ) {
                                append(art.name)
                            }
                        }
                    }
                    Text(
                        text = artistStyled,
                        color = palette.textMuted,
                        fontSize = 14.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                } else {
                    Text(
                        text = track.artistLine(),
                        color = palette.textMuted,
                        fontSize = 14.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }

            IconButton(onClick = onOpenAddPlaylist, modifier = Modifier.size(38.dp)) {
                Icon(
                    imageVector = Icons.AutoMirrored.Rounded.PlaylistAdd,
                    contentDescription = "Add to playlist",
                    tint = palette.textPrimary,
                    modifier = Modifier.size(22.dp),
                )
            }
            AnimatedLikeHeartButton(
                isLiked = isLiked,
                onClick = onToggleLike,
                buttonSize = 40.dp,
                iconSize = 24.dp,
                inactiveTint = palette.textPrimary,
            )
        }

        // 3. Sleek Monochrome Frosted Track Scrubber (expands + shows crisp tooltip while dragging)
        val bufferedFraction = (playback.bufferedMs.toFloat() / durMs.toFloat()).coerceIn(0f, 1f)
        Column(modifier = Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(2.dp)) {
            ResonaTrackScrubber(
                fraction = shownFraction,
                bufferedFraction = bufferedFraction,
                previewLabel = if (scrubbing) formatDurationMs(shownPosMs) else null,
                onScrub = { frac ->
                    scrubbing = true
                    scrubFraction = frac
                },
                onScrubFinish = {
                    scrubbing = false
                    onSeekTo((scrubFraction * durMs).toLong())
                },
                trackHeight = 4.dp,
                thumbRadius = 5.dp,
            )
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = formatDurationMs(shownPosMs),
                    color = if (scrubbing) palette.textPrimary else palette.textMuted,
                    style = TextStyle(fontFeatureSettings = "tnum"),
                    fontSize = 12.sp,
                    fontWeight = if (scrubbing) FontWeight.Bold else FontWeight.Medium,
                )
                Text(
                    text = if (playback.durationMs > 0L) formatDurationMs(playback.durationMs) else (track.duration ?: "--:--"),
                    color = palette.textMuted,
                    style = TextStyle(fontFeatureSettings = "tnum"),
                    fontSize = 12.sp,
                    fontWeight = FontWeight.Medium,
                )
            }
        }

        // 4. Symmetrical Elevated Transport Bar
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 4.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Box(
                modifier = Modifier
                    .size(44.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onToggleShuffle),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = Icons.Rounded.Shuffle,
                    contentDescription = "Shuffle",
                    tint = if (playback.shuffleEnabled) ResonaWaveMint else palette.textMuted,
                    modifier = Modifier.size(22.dp),
                )
                if (playback.shuffleEnabled) {
                    Box(
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .padding(bottom = 5.dp)
                            .size(4.dp)
                            .clip(CircleShape)
                            .background(ResonaWaveMint),
                    )
                }
            }

            Box(
                modifier = Modifier
                    .size(50.dp)
                    .clip(CircleShape)
                    .background(palette.pillBg)
                    .border(0.8.dp, palette.subtleBorder, CircleShape)
                    .clickable(onClick = onSkipPrevious),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = Icons.Rounded.SkipPrevious,
                    contentDescription = "Previous",
                    tint = palette.textPrimary,
                    modifier = Modifier.size(29.dp),
                )
            }

            PlayBufferOrbButton(
                isPlaying = playback.isPlaying,
                isLoadingOrBuffering = playback.isLoadingOrBuffering,
                onClick = onTogglePlayPause,
                size = 72.dp,
                primaryWhiteStyle = true,
                modifier = Modifier.shadow(14.dp, CircleShape, ambientColor = palette.ctaBg.copy(alpha = 0.35f)),
            )

            Box(
                modifier = Modifier
                    .size(50.dp)
                    .clip(CircleShape)
                    .background(palette.pillBg)
                    .border(0.8.dp, palette.subtleBorder, CircleShape)
                    .clickable(onClick = onSkipNext),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = Icons.Rounded.SkipNext,
                    contentDescription = "Next",
                    tint = palette.textPrimary,
                    modifier = Modifier.size(29.dp),
                )
            }

            val repeatActive = playback.repeatMode != RepeatMode.OFF
            Box(
                modifier = Modifier
                    .size(44.dp)
                    .clip(CircleShape)
                    .clickable(onClick = onCycleRepeat),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    imageVector = if (playback.repeatMode == RepeatMode.ONE) Icons.Rounded.RepeatOne else Icons.Rounded.Repeat,
                    contentDescription = "Repeat",
                    tint = if (repeatActive) ResonaWaveMint else palette.textMuted,
                    modifier = Modifier.size(22.dp),
                )
                if (repeatActive) {
                    Box(
                        modifier = Modifier
                            .align(Alignment.BottomCenter)
                            .padding(bottom = 5.dp)
                            .size(4.dp)
                            .clip(CircleShape)
                            .background(ResonaWaveMint),
                    )
                }
            }
        }
            } // end unified Core Control Deck

        // 5. Balanced middle slot keeps Play/Seekbar locked in place while lyrics fetch or remain empty
        Box(
            modifier = if (compactViewport) {
                Modifier
                    .fillMaxWidth()
                    .padding(vertical = 10.dp)
            } else {
                Modifier
                    .weight(0.76f, fill = true)
                    .fillMaxWidth()
                    .padding(vertical = 8.dp)
            },
            contentAlignment = Alignment.Center,
        ) {
        if (lyrics != null && lyrics.lines.isNotEmpty()) {
            val activeIdx = remember(lyrics, playback.positionMs, durMs) {
                lyrics.effectiveLineIndex(playback.positionMs, durMs)
            }
            val rawActive = if (activeIdx >= 0) lyrics.lines.getOrNull(activeIdx)?.text?.trim() else null
            val activeIsInstrumental = rawActive.isNullOrBlank() || rawActive == "♪" || rawActive == "♫"
            val peekNext = if (activeIdx >= 0) {
                lyrics.lines.drop(activeIdx + 1)
                    .firstOrNull { it.text.isNotBlank() && it.text.trim() != "♪" && it.text.trim() != "♫" }
                    ?.text
            } else {
                lyrics.lines.firstOrNull { it.text.isNotBlank() && it.text.trim() != "♪" && it.text.trim() != "♫" }?.text
            }
            val cardTint = lerp(palette.cardBg, palette.accent, if (palette.isDark) 0.24f else 0.12f)

            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(min = 96.dp)
                    .clip(RoundedCornerShape(18.dp))
                    .background(cardTint)
                    .border(0.8.dp, palette.specularBorder, RoundedCornerShape(18.dp))
                    .clickable(onClick = onOpenLyrics)
                    .padding(horizontal = 16.dp, vertical = 12.dp),
                verticalArrangement = Arrangement.spacedBy(6.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.SpaceBetween,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        Icon(Icons.Rounded.Lyrics, contentDescription = null, tint = ResonaWaveMint, modifier = Modifier.size(15.dp))
                        Text(
                            text = "LYRICS",
                            color = ResonaWaveMint,
                            fontSize = 11.sp,
                            fontWeight = FontWeight.ExtraBold,
                            letterSpacing = 0.8.sp,
                        )
                    }
                    Icon(Icons.Rounded.OpenInFull, contentDescription = "Open full lyrics", tint = palette.textMuted, modifier = Modifier.size(14.dp))
                }

                AnimatedContent(
                    targetState = activeIdx to (rawActive ?: ""),
                    transitionSpec = {
                        (fadeIn(tween(240)) + slideInVertically { it / 2 })
                            .togetherWith(fadeOut(tween(150)) + slideOutVertically { -it / 2 })
                    },
                    label = "liveLyricPeekLine",
                ) { (_, shownText) ->
                    Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                        if (activeIsInstrumental) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(7.dp),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.MusicNote,
                                    contentDescription = "Instrumental",
                                    tint = palette.textPrimary,
                                    modifier = Modifier.size(18.dp),
                                )
                                Text(
                                    text = "Instrumental",
                                    color = palette.textPrimary,
                                    fontSize = 15.5.sp,
                                    fontWeight = FontWeight.Bold,
                                )
                            }
                        } else {
                            Text(
                                text = shownText,
                                color = palette.textPrimary,
                                fontSize = 15.5.sp,
                                fontWeight = FontWeight.Bold,
                                maxLines = 2,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                        if (!peekNext.isNullOrBlank()) {
                            Text(
                                text = peekNext,
                                color = palette.textMuted.copy(alpha = 0.72f),
                                fontSize = 13.sp,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
            }
        }
        }

        // 6. Unified Obsidian Glass Capsule Dock (mirrors top SegmentedGlassTabs capsule)
        val eqState by ResonaAudioDsp.state.collectAsState()
        val sleepActive = playback.sleepTimerRemainingMs != null
        val sleepLabel = playback.sleepTimerRemainingMs?.let { formatDurationMs(it) } ?: "Timer"

        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(52.dp)
                .clip(CircleShape)
                .background(palette.pillBg)
                .border(0.8.dp, palette.specularBorder, CircleShape)
                .padding(horizontal = 4.dp, vertical = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            PlayerUtilitySlot(
                label = "Playlist",
                icon = Icons.AutoMirrored.Rounded.PlaylistAdd,
                active = false,
                onClick = onOpenAddPlaylist,
                modifier = Modifier.weight(1f),
            )
            Box(modifier = Modifier.width(0.8.dp).height(20.dp).background(palette.subtleBorder))
            PlayerUtilitySlot(
                label = if (eqState.enabled) "EQ On" else "EQ",
                icon = Icons.Rounded.GraphicEq,
                active = eqState.enabled,
                onClick = onOpenEqualizer,
                modifier = Modifier.weight(1f),
            )
            Box(modifier = Modifier.width(0.8.dp).height(20.dp).background(palette.subtleBorder))
            PlayerUtilitySlot(
                label = sleepLabel,
                icon = Icons.Rounded.Timer,
                active = sleepActive,
                onClick = onOpenSleepTimer,
                modifier = Modifier.weight(1f),
            )
            Box(modifier = Modifier.width(0.8.dp).height(20.dp).background(palette.subtleBorder))
            PlayerUtilitySlot(
                label = "Details",
                icon = Icons.Rounded.Info,
                active = false,
                onClick = onOpenInfoTab,
                modifier = Modifier.weight(1f),
            )
        }
        }
    }
}

@Composable
private fun PlayerUtilitySlot(
    label: String,
    icon: ImageVector,
    active: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    val interaction = remember { MutableInteractionSource() }
    val pressed by interaction.collectIsPressedAsState()
    val scale by animateFloatAsState(
        targetValue = if (pressed) 0.92f else 1f,
        animationSpec = spring(dampingRatio = 0.7f, stiffness = Spring.StiffnessMedium),
        label = "utilitySlotScale",
    )
    val fgTint by animateColorAsState(
        targetValue = if (active) ResonaWaveMint else palette.textPrimary,
        animationSpec = tween(180),
        label = "utilitySlotFg",
    )

    Column(
        modifier = modifier
            .fillMaxHeight()
            .scale(scale)
            .clip(CircleShape)
            .background(if (active) ResonaWaveMint.copy(alpha = 0.14f) else Color.Transparent)
            .clickable(interactionSource = interaction, indication = null, onClick = onClick)
            .padding(horizontal = 4.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.Center,
    ) {
        Icon(imageVector = icon, contentDescription = label, tint = fgTint, modifier = Modifier.size(17.dp))
        Text(
            text = label,
            color = if (active) ResonaWaveMint else palette.textMuted,
            fontSize = 10.5.sp,
            fontWeight = if (active) FontWeight.Bold else FontWeight.SemiBold,
            maxLines = 1,
            overflow = TextOverflow.Clip,
        )
    }
}

@Composable
private fun CompactTrackStrip(
    track: TrackItem,
    playback: PlaybackUiState,
    networkMonitor: NetworkMonitor,
    onTogglePlayPause: () -> Unit,
    onSeekTo: (Long) -> Unit,
    onOpenPlayer: () -> Unit = {},
) {
    val palette = currentGlassPalette()
    var scrubbing by remember { mutableStateOf(false) }
    var scrubFraction by remember { mutableFloatStateOf(0f) }
    val durMs = playback.durationMs.coerceAtLeast(1L)
    val liveFrac = if (playback.durationMs > 0L) (playback.positionMs.toFloat() / durMs.toFloat()).coerceIn(0f, 1f) else 0f
    val shownFrac = if (scrubbing) scrubFraction else liveFrac
    val bufFrac = if (playback.durationMs > 0L) (playback.bufferedMs.toFloat() / durMs.toFloat()).coerceIn(0f, 1f) else 0f

    GlassCard(shape = RoundedCornerShape(18.dp), onClick = onOpenPlayer) {
        Column(modifier = Modifier.padding(horizontal = 12.dp, vertical = 8.dp)) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                ResonaArtwork(
                    url = track.thumbnailUrl,
                    contentDescription = track.title,
                    cornerRadius = 10.dp,
                    networkMonitor = networkMonitor,
                    modifier = Modifier.size(40.dp),
                )
                Column(modifier = Modifier.weight(1f)) {
                    Text(track.title, color = palette.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    Text(track.artistLine(), color = palette.textMuted, fontSize = 11.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
                PlayBufferOrbButton(
                    isPlaying = playback.isPlaying,
                    isLoadingOrBuffering = playback.isLoadingOrBuffering,
                    onClick = onTogglePlayPause,
                    size = 38.dp,
                )
            }
            Spacer(modifier = Modifier.height(4.dp))
            ResonaTrackScrubber(
                fraction = shownFrac,
                bufferedFraction = bufFrac,
                onScrub = { f ->
                    scrubbing = true
                    scrubFraction = f
                },
                onScrubFinish = {
                    scrubbing = false
                    onSeekTo((scrubFraction * durMs).toLong())
                },
                trackHeight = 3.dp,
                thumbRadius = 4.5.dp,
                modifier = Modifier.height(18.dp),
            )
        }
    }
}

@Composable
private fun ResonaTrackScrubber(
    fraction: Float,
    bufferedFraction: Float = 0f,
    previewLabel: String? = null,
    onScrub: (Float) -> Unit,
    onScrubFinish: () -> Unit,
    modifier: Modifier = Modifier,
    trackHeight: Dp = 4.dp,
    thumbRadius: Dp = 5.dp,
) {
    val palette = currentGlassPalette()
    var isDragging by remember { mutableStateOf(false) }
    val activeTrackHeight by animateDpAsState(
        targetValue = if (isDragging) trackHeight + 3.5.dp else trackHeight,
        animationSpec = spring(dampingRatio = 0.72f, stiffness = Spring.StiffnessMedium),
        label = "scrubberHeight",
    )
    val activeThumbRadius by animateDpAsState(
        targetValue = if (isDragging) thumbRadius * 1.65f else thumbRadius,
        animationSpec = spring(dampingRatio = 0.68f, stiffness = Spring.StiffnessMedium),
        label = "scrubberThumb",
    )
    val latestOnScrub by rememberUpdatedState(onScrub)
    val latestOnScrubFinish by rememberUpdatedState(onScrubFinish)
    val clampedFrac = fraction.coerceIn(0f, 1f)
    val clampedBuf = bufferedFraction.coerceIn(0f, 1f)

    BoxWithConstraints(
        modifier = modifier
            .fillMaxWidth()
            .height(26.dp)
            .pointerInput(Unit) {
                detectTapGestures { offset ->
                    val frac = if (size.width > 0) (offset.x / size.width.toFloat()).coerceIn(0f, 1f) else 0f
                    latestOnScrub(frac)
                    latestOnScrubFinish()
                }
            }
            .pointerInput(Unit) {
                detectHorizontalDragGestures(
                    onDragStart = { offset ->
                        isDragging = true
                        val frac = if (size.width > 0) (offset.x / size.width.toFloat()).coerceIn(0f, 1f) else 0f
                        latestOnScrub(frac)
                    },
                    onHorizontalDrag = { change, _ ->
                        change.consume()
                        val frac = if (size.width > 0) (change.position.x / size.width.toFloat()).coerceIn(0f, 1f) else 0f
                        latestOnScrub(frac)
                    },
                    onDragEnd = {
                        isDragging = false
                        latestOnScrubFinish()
                    },
                    onDragCancel = {
                        isDragging = false
                        latestOnScrubFinish()
                    },
                )
            },
        contentAlignment = Alignment.Center,
    ) {
        val widthPx = with(LocalDensity.current) { maxWidth.toPx() }
        Canvas(modifier = Modifier.fillMaxSize()) {
            val hPx = activeTrackHeight.toPx()
            val tRadiusPx = activeThumbRadius.toPx()
            val cy = size.height / 2f
            val corner = CornerRadius(hPx / 2f, hPx / 2f)

            // Subtle frosted rail track
            drawRoundRect(
                color = palette.textPrimary.copy(alpha = 0.14f),
                topLeft = Offset(0f, cy - hPx / 2f),
                size = Size(size.width, hPx),
                cornerRadius = corner,
            )

            // Buffered trace
            if (clampedBuf > 0f) {
                drawRoundRect(
                    color = palette.textPrimary.copy(alpha = 0.25f),
                    topLeft = Offset(0f, cy - hPx / 2f),
                    size = Size(size.width * clampedBuf, hPx),
                    cornerRadius = corner,
                )
            }

            // Crisp monochrome played bar
            val fillWidth = (size.width * clampedFrac).coerceAtLeast(0f)
            if (fillWidth > 0f) {
                drawRoundRect(
                    color = palette.textPrimary,
                    topLeft = Offset(0f, cy - hPx / 2f),
                    size = Size(fillWidth, hPx),
                    cornerRadius = corner,
                )
            }

            // Clean tactile orb thumb
            val thumbX = fillWidth.coerceIn(tRadiusPx, (size.width - tRadiusPx).coerceAtLeast(tRadiusPx))
            if (isDragging) {
                drawCircle(
                    color = palette.textPrimary.copy(alpha = 0.18f),
                    radius = tRadiusPx * 1.65f,
                    center = Offset(thumbX, cy),
                )
            }
            drawCircle(
                color = palette.textPrimary,
                radius = tRadiusPx,
                center = Offset(thumbX, cy),
            )
        }

        // Live timestamp tooltip pill while actively dragging
        AnimatedVisibility(
            visible = isDragging && previewLabel != null,
            enter = fadeIn(tween(120)) + scaleIn(initialScale = 0.85f),
            exit = fadeOut(tween(120)) + scaleOut(targetScale = 0.85f),
            modifier = Modifier
                .align(Alignment.TopStart)
                .offset {
                    val pillHalfPx = 28.dp.roundToPx()
                    val cx = (widthPx * clampedFrac).toInt()
                    val clampedX = (cx - pillHalfPx).coerceIn(0, (widthPx.toInt() - pillHalfPx * 2).coerceAtLeast(0))
                    IntOffset(clampedX, -32.dp.roundToPx())
                },
        ) {
            Box(
                modifier = Modifier
                    .clip(CircleShape)
                    .background(palette.dockBg)
                    .border(0.8.dp, palette.specularBorder, CircleShape)
                    .padding(horizontal = 10.dp, vertical = 3.dp),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = previewLabel.orEmpty(),
                    color = palette.textPrimary,
                    style = TextStyle(fontFeatureSettings = "tnum"),
                    fontSize = 11.5.sp,
                    fontWeight = FontWeight.Bold,
                )
            }
        }
    }
}

@Composable
private fun SyncedLyricsPane(
    lyrics: LyricsData?,
    lyricsLoading: Boolean,
    positionMs: Long,
    durationMs: Long,
    onSeekTo: (Long) -> Unit,
    onRetryLyrics: () -> Unit,
) {
    val palette = currentGlassPalette()
    val listState = rememberLazyListState()

    if (lyrics == null || lyrics.lines.isEmpty()) {
        Box(modifier = Modifier.fillMaxSize().padding(24.dp), contentAlignment = Alignment.Center) {
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
                if (lyricsLoading) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(30.dp),
                        color = ResonaWaveMint,
                        strokeWidth = 2.6.dp,
                    )
                    Text("Finding lyrics", color = palette.textPrimary, fontSize = 17.sp, fontWeight = FontWeight.Bold)
                    Text(
                        text = "Searching synced lyrics for this track...",
                        color = palette.textMuted,
                        fontSize = 13.sp,
                        textAlign = TextAlign.Center,
                    )
                } else {
                    Icon(Icons.Rounded.MusicNote, contentDescription = null, tint = ResonaWaveMint, modifier = Modifier.size(34.dp))
                    Text("No lyrics available", color = palette.textPrimary, fontSize = 17.sp, fontWeight = FontWeight.Bold)
                    Text(
                        text = "Synced lyrics weren't found for this track yet.",
                        color = palette.textMuted,
                        fontSize = 13.sp,
                        textAlign = TextAlign.Center,
                    )
                    FrostedPillButton(
                        text = "Try Again",
                        onClick = onRetryLyrics,
                    )
                }
            }
        }
        return
    }

    val activeIdx = remember(lyrics, positionMs, durationMs) {
        lyrics.effectiveLineIndex(positionMs, durationMs)
    }

    LaunchedEffect(activeIdx) {
        if (activeIdx in lyrics.lines.indices) {
            listState.animateScrollToItem(index = (activeIdx - 1).coerceAtLeast(0))
        }
    }

    LazyColumn(
        state = listState,
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(horizontal = 22.dp, vertical = 24.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        item(key = "lyr-hdr") {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = if (lyrics.synced) "TAP ANY LINE TO SEEK" else "AUTO-TIMED LYRICS",
                    color = ResonaWaveMint,
                    fontSize = 11.sp,
                    fontWeight = FontWeight.ExtraBold,
                    letterSpacing = 0.8.sp,
                )
                lyrics.source?.takeIf { it.isNotBlank() }?.let { src ->
                    Text(src, color = palette.textMuted, fontSize = 11.sp)
                }
            }
        }
        itemsIndexed(lyrics.lines) { idx, line ->
            val isActive = idx == activeIdx
            val isPast = activeIdx >= 0 && idx < activeIdx
            val scale by animateFloatAsState(
                targetValue = if (isActive) 1.04f else 1f,
                animationSpec = tween(220),
                label = "lyricScale",
            )
            val lineColor by animateColorAsState(
                targetValue = when {
                    isActive -> palette.textPrimary
                    isPast -> palette.textMuted.copy(alpha = 0.38f)
                    else -> palette.textMuted.copy(alpha = 0.56f)
                },
                animationSpec = tween(240),
                label = "lyricColor",
            )
            val trimmed = line.text.trim()
            if (trimmed.isEmpty() || trimmed == "♪" || trimmed == "♫") {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    modifier = Modifier
                        .fillMaxWidth()
                        .scale(scale)
                        .clickable(enabled = line.startTimeMs != null) {
                            line.startTimeMs?.let(onSeekTo)
                        },
                ) {
                    Icon(
                        imageVector = Icons.Rounded.MusicNote,
                        contentDescription = "Instrumental",
                        tint = lineColor,
                        modifier = Modifier.size(if (isActive) 24.dp else 19.dp),
                    )
                    Text(
                        text = "Instrumental",
                        color = lineColor,
                        fontSize = if (isActive) 20.sp else 16.sp,
                        fontWeight = if (isActive) FontWeight.Bold else FontWeight.Medium,
                    )
                }
            } else {
                Text(
                    text = line.text,
                    color = lineColor,
                    fontSize = if (isActive) 23.sp else 18.sp,
                    lineHeight = if (isActive) 30.sp else 25.sp,
                    fontWeight = if (isActive) FontWeight.ExtraBold else FontWeight.SemiBold,
                    modifier = Modifier
                        .fillMaxWidth()
                        .scale(scale)
                        .clickable(enabled = line.startTimeMs != null) {
                            line.startTimeMs?.let(onSeekTo)
                        },
                )
            }
        }
    }
}

@Composable
private fun InfiniteQueuePane(
    playback: PlaybackUiState,
    loadingMore: Boolean,
    networkMonitor: NetworkMonitor,
    onPlayIndex: (Int) -> Unit,
    onMoveItem: (Int, Int) -> Unit,
    onRemoveItem: (Int) -> Unit,
    onLoadMoreRecommendations: () -> Unit,
) {
    val palette = currentGlassPalette()
    val listState = rememberLazyListState()

    val nearBottom by remember {
        derivedStateOf {
            val total = listState.layoutInfo.totalItemsCount
            val last = listState.layoutInfo.visibleItemsInfo.lastOrNull()?.index ?: 0
            total > 0 && last >= total - 3
        }
    }

    LaunchedEffect(nearBottom, playback.queue.size) {
        if (nearBottom && playback.queue.isNotEmpty() && !loadingMore) {
            onLoadMoreRecommendations()
        }
    }

    LazyColumn(
        state = listState,
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(16.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        item(key = "q-hdr") {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = "Up Next (${playback.queue.size})",
                    color = palette.textPrimary,
                    fontSize = 17.sp,
                    fontWeight = FontWeight.ExtraBold,
                )
                Box(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(ResonaWaveMint.copy(alpha = 0.14f))
                        .padding(horizontal = 10.dp, vertical = 4.dp),
                ) {
                    Text("Smart Radio", color = ResonaWaveMint, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                }
            }
        }

        itemsIndexed(playback.queue, key = { idx, item -> "q_${idx}_${item.videoId}" }) { idx, track ->
            val current = idx == playback.currentQueueIndex
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(14.dp))
                    .background(if (current) palette.pillActiveBg else Color.Transparent)
                    .clickable { onPlayIndex(idx) }
                    .padding(horizontal = 8.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                ResonaArtwork(
                    url = track.thumbnailUrl,
                    contentDescription = track.title,
                    cornerRadius = 8.dp,
                    networkMonitor = networkMonitor,
                    modifier = Modifier.size(46.dp),
                )
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = track.title,
                        color = if (current) ResonaWaveMint else palette.textPrimary,
                        fontSize = 14.sp,
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                    Text(
                        text = track.artistLine(),
                        color = palette.textMuted,
                        fontSize = 12.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
                if (!current) {
                    if (idx > playback.currentQueueIndex + 1) {
                        IconButton(onClick = { onMoveItem(idx, idx - 1) }, modifier = Modifier.size(28.dp)) {
                            Icon(Icons.Rounded.ArrowUpward, contentDescription = "Move up", tint = palette.textMuted, modifier = Modifier.size(16.dp))
                        }
                    }
                    if (idx < playback.queue.lastIndex) {
                        IconButton(onClick = { onMoveItem(idx, idx + 1) }, modifier = Modifier.size(28.dp)) {
                            Icon(Icons.Rounded.ArrowDownward, contentDescription = "Move down", tint = palette.textMuted, modifier = Modifier.size(16.dp))
                        }
                    }
                    IconButton(onClick = { onRemoveItem(idx) }, modifier = Modifier.size(28.dp)) {
                        Icon(Icons.Rounded.Close, contentDescription = "Remove", tint = palette.textMuted, modifier = Modifier.size(16.dp))
                    }
                }
            }
        }

        if (loadingMore) {
            item(key = "q-loading-more") {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(vertical = 10.dp),
                    horizontalArrangement = Arrangement.Center,
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp, color = ResonaWaveMint)
                    Spacer(modifier = Modifier.width(8.dp))
                    Text("Finding 15 similar tracks...", color = palette.textMuted, fontSize = 12.sp)
                }
            }
        }
    }
}

@Composable
private fun ArtistAndSongInfoPane(
    track: TrackItem,
    playback: PlaybackUiState,
    artistInfo: ArtistDetailData?,
    networkMonitor: NetworkMonitor,
    onOpenArtistPage: (String) -> Unit,
    onOpenSongInfo: () -> Unit,
    onOpenAddPlaylist: () -> Unit,
) {
    val palette = currentGlassPalette()
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(18.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        item(key = "song-meta-card") {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Song Details", color = palette.textPrimary, fontSize = 17.sp, fontWeight = FontWeight.ExtraBold)
                InfoKeyValue("Title", track.title)
                InfoKeyValue("Artists", track.artistLine())
                track.album?.name?.takeIf { it.isNotBlank() }?.let { InfoKeyValue("Album", it) }
                track.duration?.takeIf { it.isNotBlank() }?.let { InfoKeyValue("Duration", it) }
                FrostedPillButton("Add to Playlist", leadingIcon = Icons.AutoMirrored.Rounded.PlaylistAdd, compact = true, onClick = onOpenAddPlaylist)
            }
        }

        item(key = "artist-bio-card") {
            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("About Artist", color = palette.textPrimary, fontSize = 17.sp, fontWeight = FontWeight.ExtraBold)
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    ResonaArtwork(
                        url = artistInfo?.thumbnailUrl ?: track.thumbnailUrl,
                        contentDescription = track.artistLine(),
                        circle = true,
                        networkMonitor = networkMonitor,
                        modifier = Modifier.size(58.dp),
                    )
                    Column(modifier = Modifier.weight(1f)) {
                        Text(artistInfo?.name ?: track.artistLine(), color = palette.textPrimary, fontSize = 16.5.sp, fontWeight = FontWeight.Bold)
                        artistInfo?.subscribers?.let {
                            Text(it, color = palette.textMuted, fontSize = 12.5.sp)
                        }
                    }
                    val artistId = artistInfo?.channelId ?: track.artists.firstOrNull()?.id
                    if (!artistId.isNullOrBlank()) {
                        FrostedPillButton(
                            text = "Profile",
                            primary = true,
                            compact = true,
                            onClick = { onOpenArtistPage(artistId) },
                        )
                    }
                }
                val bio = artistInfo?.description?.trim().orEmpty()
                if (bio.isNotEmpty()) {
                    Text(
                        text = bio,
                        color = palette.textMuted,
                        fontSize = 13.5.sp,
                        lineHeight = 20.sp,
                    )
                } else {
                    Text(
                        text = "Loading full artist biography...",
                        color = palette.textMuted.copy(alpha = 0.7f),
                        fontSize = 12.5.sp,
                    )
                }
            }
        }
    }
}

@Composable
fun InfoKeyValue(label: String, value: String) {
    val palette = currentGlassPalette()
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(label, color = palette.textMuted, fontSize = 13.sp)
        Text(
            text = value,
            color = palette.textPrimary,
            fontSize = 13.sp,
            fontWeight = FontWeight.SemiBold,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis,
            modifier = Modifier.padding(start = 16.dp),
        )
    }
}
