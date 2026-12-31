package com.resona.music.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.History
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.LibraryTab
import com.resona.music.model.MainTab
import com.resona.music.model.MediaCardItem
import com.resona.music.model.MoodItem
import com.resona.music.model.SearchFilter
import com.resona.music.model.SearchResponseData
import com.resona.music.model.TrackItem
import com.resona.music.ui.components.FrostedPillButton
import com.resona.music.ui.components.MediaGridCard
import com.resona.music.ui.components.ResonaArtwork
import com.resona.music.ui.components.SegmentedGlassTabs
import com.resona.music.ui.components.ShimmerBox
import com.resona.music.ui.components.TrackRowItem
import com.resona.music.ui.components.horizontalEdgeFade
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette

/**
 * Pure top-driven Mobile Search Surface:
 * Sits cleanly BELOW the Top Floating Search Bar on a 100% opaque obsidian canvas
 * with clean IME padding so zero items ever collide with the status bar or floating dock.
 */
@OptIn(ExperimentalLayoutApi::class)
@Composable
fun SearchOverlay(
    query: String,
    recentSearches: List<String>,
    suggestions: List<String>,
    activeFilter: SearchFilter,
    results: SearchResponseData?,
    isLoading: Boolean,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onSelectRecent: (String) -> Unit,
    onRemoveRecent: (String) -> Unit,
    onClearAllRecent: () -> Unit,
    onSelectSuggestion: (String) -> Unit,
    onSelectFilter: (SearchFilter) -> Unit,
    onQuickJumpTab: (MainTab, LibraryTab?) -> Unit,
    onQuickJumpNowPlaying: () -> Unit,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
    onOpenCard: (MediaCardItem) -> Unit,
    onOpenMood: (String) -> Unit = onSelectRecent,
) {
    val palette = currentGlassPalette()
    val showResults = query.trim().isNotEmpty()

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(palette.canvasObsidian)
            .pointerInput(Unit) {}
            .imePadding(),
    ) {
        LazyColumn(
            modifier = Modifier.fillMaxSize(),
            contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 8.dp, bottom = bottomPadding + 28.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            if (!showResults) {
                if (recentSearches.isNotEmpty()) {
                    item(key = "search-recent") {
                        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = "RECENT SEARCHES",
                                    color = palette.textMuted,
                                    fontSize = 11.5.sp,
                                    fontWeight = FontWeight.Bold,
                                    letterSpacing = 0.7.sp,
                                )
                                Text(
                                    text = "Clear all",
                                    color = ResonaWaveMint,
                                    fontSize = 12.5.sp,
                                    fontWeight = FontWeight.SemiBold,
                                    modifier = Modifier
                                        .clip(CircleShape)
                                        .clickable(onClick = onClearAllRecent)
                                        .padding(horizontal = 8.dp, vertical = 4.dp),
                                )
                            }
                            FlowRow(
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                recentSearches.forEach { term ->
                                    Row(
                                        modifier = Modifier
                                            .clip(CircleShape)
                                            .background(palette.cardBg)
                                            .border(0.8.dp, palette.subtleBorder, CircleShape)
                                            .clickable { onSelectRecent(term) }
                                            .padding(start = 12.dp, end = 8.dp, top = 7.dp, bottom = 7.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                                    ) {
                                        Icon(Icons.Rounded.History, contentDescription = null, tint = palette.textMuted, modifier = Modifier.size(14.dp))
                                        Text(term, color = palette.textPrimary, fontSize = 13.sp, fontWeight = FontWeight.Medium)
                                        Icon(
                                            imageVector = Icons.Rounded.Close,
                                            contentDescription = "Remove search",
                                            tint = palette.textMuted,
                                            modifier = Modifier
                                                .size(15.dp)
                                                .clickable { onRemoveRecent(term) },
                                        )
                                    }
                                }
                            }
                        }
                    }
                }

                item(key = "search-vibes") {
                    val quickVibes = listOf(
                        MoodItem("Energize", subtitle = "High-tempo boost"),
                        MoodItem("Chill", subtitle = "Relax & unwind"),
                        MoodItem("Focus", subtitle = "Deep concentration"),
                        MoodItem("Workout", subtitle = "Cardio & gym"),
                        MoodItem("Party", subtitle = "Upbeat dancefloor"),
                        MoodItem("Romance", subtitle = "Warm acoustic"),
                    )
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        Text(
                            text = "EXPLORE VIBES",
                            color = palette.textMuted,
                            fontSize = 11.5.sp,
                            fontWeight = FontWeight.Bold,
                            letterSpacing = 0.7.sp,
                        )
                        quickVibes.chunked(2).forEach { pair ->
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                pair.forEach { mood ->
                                    MoodVisualTile(
                                        mood = mood,
                                        onClick = { onOpenMood(mood.title) },
                                        modifier = Modifier.weight(1f),
                                    )
                                }
                            }
                        }
                    }
                }
            } else {
                item(key = "search-controls") {
                    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                        if (suggestions.isNotEmpty()) {
                            val sugScroll = rememberScrollState()
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .horizontalEdgeFade(sugScroll, fadeWidth = 22.dp)
                                    .horizontalScroll(sugScroll),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                suggestions.forEach { s ->
                                    Row(
                                        modifier = Modifier
                                            .clip(CircleShape)
                                            .background(palette.pillBg)
                                            .border(0.8.dp, palette.subtleBorder, CircleShape)
                                            .clickable { onSelectSuggestion(s) }
                                            .padding(horizontal = 12.dp, vertical = 7.dp),
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(6.dp),
                                    ) {
                                        Icon(Icons.Rounded.Search, contentDescription = null, tint = palette.textMuted, modifier = Modifier.size(14.dp))
                                        Text(s, color = palette.textPrimary, fontSize = 12.5.sp)
                                    }
                                }
                            }
                        }

                        SegmentedGlassTabs(
                            labels = SearchFilter.entries.map { it.label },
                            selectedIndex = activeFilter.ordinal,
                            onSelect = { idx -> onSelectFilter(SearchFilter.entries[idx]) },
                        )
                    }
                }

                if (isLoading && results == null) {
                    item(key = "search-skeleton") {
                        Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                CircularProgressIndicator(modifier = Modifier.size(16.dp), strokeWidth = 2.dp, color = ResonaWaveMint)
                                Text("Searching music...", color = palette.textMuted, fontSize = 13.sp)
                            }
                            repeat(5) { ShimmerBox(modifier = Modifier.fillMaxWidth().height(64.dp), shape = RoundedCornerShape(12.dp)) }
                        }
                    }
                }

                if (results != null) {
                    val topCard = results.topResult
                    val topTrack = results.topTrack
                    if (topCard != null) {
                        item(key = "search-top") {
                            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text(
                                    text = "TOP RESULT",
                                    color = palette.textMuted,
                                    fontSize = 11.5.sp,
                                    fontWeight = FontWeight.Bold,
                                    letterSpacing = 0.7.sp,
                                )
                                Box(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .clip(RoundedCornerShape(20.dp))
                                        .background(
                                            Brush.horizontalGradient(
                                                listOf(palette.accent.copy(alpha = 0.22f), palette.cardBg),
                                            ),
                                        )
                                        .border(0.8.dp, palette.specularBorder, RoundedCornerShape(20.dp))
                                        .clickable {
                                            if (topTrack != null) onPlayTrack(topTrack, results.tracks)
                                            else onOpenCard(topCard)
                                        }
                                        .padding(14.dp),
                                ) {
                                    Row(
                                        verticalAlignment = Alignment.CenterVertically,
                                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                                    ) {
                                        ResonaArtwork(
                                            url = topCard.thumbnailUrl,
                                            contentDescription = topCard.title,
                                            cornerRadius = 14.dp,
                                            circle = topCard.kind == "artist",
                                            networkMonitor = networkMonitor,
                                            modifier = Modifier.size(70.dp),
                                        )
                                        Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                                            Text(
                                                text = topCard.title,
                                                color = palette.textPrimary,
                                                fontSize = 17.sp,
                                                fontWeight = FontWeight.ExtraBold,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                            if (topCard.subtitle.isNotBlank()) {
                                                Text(
                                                    text = topCard.subtitle,
                                                    color = palette.textMuted,
                                                    fontSize = 12.5.sp,
                                                    maxLines = 1,
                                                    overflow = TextOverflow.Ellipsis,
                                                )
                                            }
                                        }
                                        if (topTrack != null) {
                                            Icon(
                                                imageVector = Icons.AutoMirrored.Rounded.PlaylistAdd,
                                                contentDescription = "Add to Queue",
                                                tint = palette.textMuted,
                                                modifier = Modifier
                                                    .size(24.dp)
                                                    .clickable { onEnqueueTrack(topTrack) },
                                            )
                                            FrostedPillButton(
                                                text = "Play",
                                                primary = true,
                                                compact = true,
                                                onClick = { onPlayTrack(topTrack, results.tracks) },
                                            )
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Official YouTube Music Tracks prioritized above raw Videos
                    if (results.tracks.isNotEmpty()) {
                        item(key = "search-songs-hdr") {
                            Text(
                                text = "SONGS",
                                color = palette.textMuted,
                                fontSize = 11.5.sp,
                                fontWeight = FontWeight.Bold,
                                letterSpacing = 0.7.sp,
                            )
                        }
                        items(results.tracks, key = { "st_${it.videoId}" }) { track ->
                            TrackRowItem(
                                track = track,
                                isActive = track.videoId == activeVideoId,
                                isBuffering = isBuffering,
                                networkMonitor = networkMonitor,
                                onPlay = { onPlayTrack(track, results.tracks) },
                                onAddQueue = { onEnqueueTrack(track) },
                                onMore = { onTrackMore(track) },
                            )
                        }
                    }

                    if (results.artists.isNotEmpty()) {
                        item(key = "search-artists") {
                            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text("ARTISTS", color = palette.textMuted, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
                                LazyRow(horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                                    items(results.artists, key = { "sa_${it.id}" }) { art ->
                                        MediaGridCard(art, networkMonitor, onClick = { onOpenCard(art) }, modifier = Modifier.width(124.dp))
                                    }
                                }
                            }
                        }
                    }

                    if (results.albums.isNotEmpty() || results.playlists.isNotEmpty()) {
                        val collections = results.albums + results.playlists
                        item(key = "search-collections") {
                            Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text("ALBUMS & PLAYLISTS", color = palette.textMuted, fontSize = 11.5.sp, fontWeight = FontWeight.Bold)
                                LazyRow(horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                                    items(collections, key = { "sc_${it.id}_${it.kind}" }) { item ->
                                        MediaGridCard(item, networkMonitor, onClick = { onOpenCard(item) }, modifier = Modifier.width(142.dp))
                                    }
                                }
                            }
                        }
                    }

                    if (results.videos.isNotEmpty()) {
                        item(key = "search-videos-hdr") {
                            Text(
                                text = "VIDEOS",
                                color = palette.textMuted,
                                fontSize = 11.5.sp,
                                fontWeight = FontWeight.Bold,
                                letterSpacing = 0.7.sp,
                            )
                        }
                        items(results.videos.take(8), key = { "sv_${it.videoId}" }) { vid ->
                            TrackRowItem(
                                track = vid,
                                isActive = vid.videoId == activeVideoId,
                                isBuffering = isBuffering,
                                networkMonitor = networkMonitor,
                                onPlay = { onPlayTrack(vid, results.videos) },
                                onAddQueue = { onEnqueueTrack(vid) },
                                onMore = { onTrackMore(vid) },
                            )
                        }
                    }
                }
            }
        }
    }
}
