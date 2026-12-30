package com.resona.music.ui.components

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Spring
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.spring
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectVerticalDragGestures
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.Explore
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.Home
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Settings
import androidx.compose.material.icons.rounded.SkipNext
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.scale
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.R
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.MainTab
import com.resona.music.model.PlaybackUiState
import com.resona.music.model.StreamLoadStatus
import com.resona.music.model.TrackItem
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette

/**
 * Pure standalone Mobile Bottom Dock:
 * - Soft vertical gradient scrim underneath so background list items dissolve cleanly and never bleed below the gesture bar.
 * - Floating Mini-Player bar stacked cleanly with album-accent tint, play/pause/skip controls & live edge progress.
 * - Dedicated 4-tab Bottom Navigation Bar (Home, Discover, Library, Liked) — Search stays cleanly up top!
 */
@Composable
fun FloatingBottomDock(
    activeTab: MainTab?,
    searchExpanded: Boolean,
    playback: PlaybackUiState,
    isLiked: Boolean,
    isOnline: Boolean,
    networkMonitor: NetworkMonitor,
    onSelectTab: (MainTab) -> Unit,
    onTogglePlayPause: () -> Unit,
    onSkipNext: () -> Unit,
    onToggleLike: () -> Unit,
    onExpandNowPlaying: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    val showSlowRibbon = playback.status == StreamLoadStatus.RETRYING_SLOW_NETWORK ||
        (!isOnline && playback.activeTrack != null)

    Box(
        modifier = modifier
            .fillMaxWidth()
            .background(
                Brush.verticalGradient(
                    0f to Color.Transparent,
                    0.28f to palette.canvasObsidian.copy(alpha = 0.88f),
                    0.72f to palette.canvasObsidian.copy(alpha = 0.98f),
                    1f to palette.canvasObsidian,
                ),
            ),
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(start = 14.dp, end = 14.dp, top = 16.dp, bottom = 10.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            AnimatedVisibility(
                visible = showSlowRibbon,
                enter = fadeIn() + expandVertically(),
                exit = fadeOut() + shrinkVertically(),
            ) {
                Row(
                    modifier = Modifier
                        .clip(CircleShape)
                        .background(palette.dockBg)
                        .border(0.8.dp, palette.warning.copy(alpha = 0.45f), CircleShape)
                        .padding(horizontal = 14.dp, vertical = 5.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    CircularProgressIndicator(
                        modifier = Modifier.size(12.dp),
                        strokeWidth = 1.8.dp,
                        color = palette.warning,
                    )
                    Text(
                        text = "Reconnecting stream & artwork...",
                        color = palette.textPrimary,
                        fontSize = 11.5.sp,
                        fontWeight = FontWeight.Medium,
                    )
                }
            }

            AnimatedVisibility(
                visible = playback.activeTrack != null && !searchExpanded,
                enter = fadeIn(tween(180)) + expandVertically(expandFrom = Alignment.Bottom),
                exit = fadeOut(tween(140)) + shrinkVertically(shrinkTowards = Alignment.Bottom),
            ) {
                val active = playback.activeTrack
                if (active != null) {
                    MiniPlayerPill(
                        track = active,
                        playback = playback,
                        isLiked = isLiked,
                        networkMonitor = networkMonitor,
                        onExpand = onExpandNowPlaying,
                        onTogglePlayPause = onTogglePlayPause,
                        onSkipNext = onSkipNext,
                        onToggleLike = onToggleLike,
                    )
                }
            }

            // Pure 4-tab Mobile Navigation Dock with smooth gliding pill indicator
            AnimatedVisibility(
                visible = !searchExpanded,
                enter = fadeIn(tween(160)),
                exit = fadeOut(tween(120)),
            ) {
                val selectedIdx = activeTab?.let { MainTab.entries.indexOf(it) } ?: -1
                BoxWithConstraints(
                    modifier = Modifier
                        .fillMaxWidth()
                        .height(62.dp)
                        .shadow(16.dp, RoundedCornerShape(30.dp), ambientColor = Color.Black.copy(alpha = 0.45f))
                        .clip(RoundedCornerShape(30.dp))
                        .background(palette.dockBg)
                        .border(0.8.dp, palette.specularBorder, RoundedCornerShape(30.dp))
                        .padding(horizontal = 6.dp, vertical = 6.dp),
                ) {
                    val tabs = MainTab.entries
                    val slotWidth = maxWidth / tabs.size
                    if (selectedIdx >= 0) {
                        val pillX by animateDpAsState(
                            targetValue = slotWidth * selectedIdx,
                            animationSpec = spring(dampingRatio = 0.78f, stiffness = Spring.StiffnessMediumLow),
                            label = "bottomNavPillGlide",
                        )
                        Box(
                            modifier = Modifier
                                .offset(x = pillX)
                                .width(slotWidth)
                                .fillMaxHeight()
                                .clip(RoundedCornerShape(24.dp))
                                .background(palette.ctaBg),
                        )
                    }

                    Row(
                        modifier = Modifier.fillMaxSize(),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        tabs.forEach { tab ->
                            val selected = activeTab == tab
                            val icon = when (tab) {
                                MainTab.HOME -> Icons.Rounded.Home
                                MainTab.DISCOVER -> Icons.Rounded.Explore
                                MainTab.LIBRARY -> Icons.Rounded.LibraryMusic
                                MainTab.LIKED -> Icons.Rounded.Favorite
                            }
                            FloatingTabButton(
                                label = tab.label,
                                icon = icon,
                                selected = selected,
                                showSolidBg = false,
                                onClick = { onSelectTab(tab) },
                                modifier = Modifier.weight(1f),
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun FloatingTabButton(
    label: String,
    icon: ImageVector,
    selected: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    showSolidBg: Boolean = true,
) {
    val palette = currentGlassPalette()
    val iconScale by animateFloatAsState(
        targetValue = if (selected) 1.1f else 0.96f,
        animationSpec = spring(dampingRatio = 0.65f, stiffness = Spring.StiffnessMedium),
        label = "tabIconScale",
    )
    val fg by animateColorAsState(
        targetValue = if (selected) palette.ctaFg else palette.textMuted,
        animationSpec = tween(200),
        label = "tabFgColor",
    )

    Box(
        modifier = modifier
            .fillMaxHeight()
            .clip(RoundedCornerShape(24.dp))
            .background(if (showSolidBg && selected) palette.ctaBg else Color.Transparent)
            .clickable(
                interactionSource = remember { MutableInteractionSource() },
                indication = null,
                onClick = onClick,
            ),
        contentAlignment = Alignment.Center,
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.Center,
        ) {
            Icon(
                imageVector = icon,
                contentDescription = label,
                tint = fg,
                modifier = Modifier
                    .size(19.dp)
                    .scale(iconScale),
            )
            Text(
                text = label,
                color = fg,
                fontSize = 10.5.sp,
                fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                maxLines = 1,
                overflow = TextOverflow.Clip,
            )
        }
    }
}

@Composable
fun MiniPlayerPill(
    track: TrackItem,
    playback: PlaybackUiState,
    isLiked: Boolean,
    networkMonitor: NetworkMonitor,
    onExpand: () -> Unit,
    onTogglePlayPause: () -> Unit,
    onSkipNext: () -> Unit,
    onToggleLike: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    val progress = if (playback.durationMs > 0L) {
        (playback.positionMs.toFloat() / playback.durationMs.toFloat()).coerceIn(0f, 1f)
    } else 0f
    val cardTint = lerp(palette.dockBg, palette.accent, if (palette.isDark) 0.16f else 0.08f)

    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(62.dp)
            .shadow(14.dp, RoundedCornerShape(18.dp), ambientColor = Color.Black.copy(alpha = 0.45f))
            .clip(RoundedCornerShape(18.dp))
            .background(cardTint)
            .border(0.8.dp, palette.specularBorder, RoundedCornerShape(18.dp))
            .clickable(onClick = onExpand)
            .pointerInput(Unit) {
                detectVerticalDragGestures { _, dragAmount ->
                    if (dragAmount < -18f) onExpand()
                }
            },
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .fillMaxHeight()
                .padding(horizontal = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            ResonaArtwork(
                url = track.thumbnailUrl,
                contentDescription = track.title,
                cornerRadius = 11.dp,
                networkMonitor = networkMonitor,
                modifier = Modifier.size(44.dp),
                targetSizePx = 220,
            )
            Spacer(modifier = Modifier.width(10.dp))
            Column(modifier = Modifier.weight(1f)) {
                Text(
                    text = track.title,
                    color = palette.textPrimary,
                    fontSize = 13.5.sp,
                    fontWeight = FontWeight.Bold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                Text(
                    text = if (playback.status == StreamLoadStatus.RETRYING_SLOW_NETWORK) {
                        "Reconnecting · ${track.artistLine()}"
                    } else track.artistLine(),
                    color = palette.textMuted,
                    fontSize = 11.5.sp,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
            }
            AnimatedLikeHeartButton(
                isLiked = isLiked,
                onClick = onToggleLike,
                buttonSize = 36.dp,
                iconSize = 20.dp,
                inactiveTint = palette.textMuted,
            )
            Spacer(modifier = Modifier.width(2.dp))
            PlayBufferOrbButton(
                isPlaying = playback.isPlaying,
                isLoadingOrBuffering = playback.isLoadingOrBuffering,
                onClick = onTogglePlayPause,
                size = 38.dp,
                primaryWhiteStyle = true,
            )
            IconButton(onClick = onSkipNext, modifier = Modifier.size(34.dp)) {
                Icon(
                    imageVector = Icons.Rounded.SkipNext,
                    contentDescription = "Next track",
                    tint = palette.textPrimary,
                    modifier = Modifier.size(21.dp),
                )
            }
        }

        // Sleek bottom progress trace
        Box(
            modifier = Modifier
                .align(Alignment.BottomStart)
                .fillMaxWidth()
                .height(2.5.dp)
                .background(palette.subtleBorder),
        ) {
            Box(
                modifier = Modifier
                    .fillMaxWidth(progress)
                    .fillMaxHeight()
                    .background(ResonaWaveMint.copy(alpha = 0.9f)),
            )
        }
    }
}

@Composable
fun TabletNavigationRail(
    activeTab: MainTab?,
    searchExpanded: Boolean,
    isSettingsActive: Boolean,
    onSelectTab: (MainTab) -> Unit,
    onOpenSearch: () -> Unit,
    onOpenSettings: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    Column(
        modifier = modifier
            .padding(start = 14.dp, top = 16.dp, bottom = 16.dp)
            .width(84.dp)
            .fillMaxHeight()
            .clip(RoundedCornerShape(26.dp))
            .background(palette.dockBg)
            .border(0.8.dp, palette.specularBorder, RoundedCornerShape(26.dp))
            .padding(vertical = 16.dp, horizontal = 8.dp),
        horizontalAlignment = Alignment.CenterHorizontally,
        verticalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(44.dp)
                    .clip(RoundedCornerShape(14.dp))
                    .background(Color(0xFF0A101E))
                    .border(0.8.dp, palette.specularBorder, RoundedCornerShape(14.dp)),
                contentAlignment = Alignment.Center,
            ) {
                Image(
                    painter = painterResource(id = R.drawable.ic_resona_wave),
                    contentDescription = "Resona",
                    modifier = Modifier.size(28.dp),
                )
            }
            Spacer(modifier = Modifier.height(6.dp))
            MainTab.entries.forEach { tab ->
                val selected = !searchExpanded && activeTab == tab
                val icon = when (tab) {
                    MainTab.HOME -> Icons.Rounded.Home
                    MainTab.DISCOVER -> Icons.Rounded.Explore
                    MainTab.LIBRARY -> Icons.Rounded.LibraryMusic
                    MainTab.LIKED -> Icons.Rounded.Favorite
                }
                FloatingTabButton(
                    label = tab.label,
                    icon = icon,
                    selected = selected,
                    onClick = { onSelectTab(tab) },
                    modifier = Modifier.fillMaxWidth().height(52.dp),
                )
            }
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(1.dp)
                    .padding(horizontal = 8.dp)
                    .background(palette.subtleBorder),
            )
            FloatingTabButton(
                label = "Search",
                icon = Icons.Rounded.Search,
                selected = searchExpanded,
                onClick = onOpenSearch,
                modifier = Modifier.fillMaxWidth().height(52.dp),
            )
        }

        FloatingTabButton(
            label = "Account",
            icon = Icons.Rounded.Settings,
            selected = isSettingsActive,
            onClick = onOpenSettings,
            modifier = Modifier.fillMaxWidth().height(52.dp),
        )
    }
}
