package com.resona.music.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.KeyboardArrowRight
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.AppConfig
import com.resona.music.model.LibraryTab
import com.resona.music.model.MediaCardItem
import com.resona.music.model.TrackItem
import com.resona.music.ui.components.FrostedPillButton
import com.resona.music.ui.components.MediaGridCard
import com.resona.music.ui.components.PageBackPill
import com.resona.music.ui.components.ResonaArtwork
import com.resona.music.ui.components.SegmentedGlassTabs
import com.resona.music.ui.components.TrackRowItem
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette

@Composable
fun LibraryScreen(
    config: AppConfig,
    selectedTab: LibraryTab,
    isCompactWidth: Boolean,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onSelectTab: (LibraryTab) -> Unit,
    onOpenNewPlaylist: () -> Unit,
    onOpenLiked: () -> Unit,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
    onOpenCard: (MediaCardItem) -> Unit,
    onClearRecent: () -> Unit,
    downloadedTracks: List<TrackItem> = emptyList(),
    onRemoveDownload: (String) -> Unit = {},
    onClearDownloads: () -> Unit = {},
) {
    val palette = currentGlassPalette()
    val cols = if (isCompactWidth) 2 else 4
    val syncedSongs = remember(config.likedTracks, config.recentlyPlayed, config.localPlaylists) {
        (config.likedTracks + config.recentlyPlayed + config.localPlaylists.flatMap { it.tracks }).distinctBy { it.videoId }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 6.dp, bottom = bottomPadding + 18.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item(key = "lib-header") {
            Column(
                modifier = Modifier.padding(horizontal = 16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween,
                ) {
                    Text(
                        text = "Your Library",
                        color = palette.textPrimary,
                        fontSize = 26.sp,
                        fontWeight = FontWeight.ExtraBold,
                    )
                    FrostedPillButton(
                        text = "New Playlist",
                        leadingIcon = Icons.Rounded.Add,
                        compact = true,
                        onClick = onOpenNewPlaylist,
                    )
                }

                SegmentedGlassTabs(
                    labels = LibraryTab.entries.map { it.label },
                    selectedIndex = selectedTab.ordinal,
                    onSelect = { idx -> onSelectTab(LibraryTab.entries[idx]) },
                )
            }
        }

        when (selectedTab) {
            LibraryTab.PLAYLISTS -> {
                item(key = "lib-liked-pinned") {
                    Box(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp)
                            .clip(RoundedCornerShape(20.dp))
                            .background(
                                Brush.linearGradient(
                                    listOf(
                                        ResonaWaveMint.copy(alpha = 0.30f),
                                        Color(0xFF10323B).copy(alpha = 0.65f),
                                        palette.cardBg,
                                    ),
                                ),
                            )
                            .border(0.8.dp, ResonaWaveMint.copy(alpha = 0.35f), RoundedCornerShape(20.dp))
                            .clickable(onClick = onOpenLiked)
                            .padding(16.dp),
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(56.dp)
                                    .clip(RoundedCornerShape(14.dp))
                                    .background(palette.ctaBg),
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.Favorite,
                                    contentDescription = "Liked Songs",
                                    tint = ResonaWaveMint,
                                    modifier = Modifier.size(28.dp),
                                )
                            }
                            Column(modifier = Modifier.weight(1f)) {
                                Text("Liked Songs", color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.ExtraBold)
                                Text(
                                    text = "${config.likedTracks.size} saved favorites",
                                    color = palette.textMuted,
                                    fontSize = 13.sp,
                                )
                            }
                            Icon(
                                imageVector = Icons.AutoMirrored.Rounded.KeyboardArrowRight,
                                contentDescription = null,
                                tint = palette.textPrimary,
                            )
                        }
                    }
                }

                if (config.localPlaylists.isEmpty()) {
                    item(key = "lib-pl-empty") {
                        EmptyLibraryNotice(
                            title = "No playlists yet",
                            body = "Create a playlist to organize your songs.",
                            ctaText = "Create Playlist",
                            onCta = onOpenNewPlaylist,
                        )
                    }
                } else {
                    val plCards = config.localPlaylists.map { it.toCard() }
                    items(plCards.chunked(cols)) { row ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp),
                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                        ) {
                            row.forEach { card ->
                                MediaGridCard(
                                    card = card,
                                    networkMonitor = networkMonitor,
                                    onClick = { onOpenCard(card) },
                                    modifier = Modifier.weight(1f),
                                )
                            }
                            repeat(cols - row.size) { Spacer(modifier = Modifier.weight(1f)) }
                        }
                    }
                }
            }

            LibraryTab.SONGS -> {
                if (syncedSongs.isEmpty()) {
                    item {
                        EmptyLibraryNotice(
                            title = "No songs yet",
                            body = "Played and liked songs appear here.",
                        )
                    }
                } else {
                    items(syncedSongs, key = { "ls_${it.videoId}" }) { track ->
                        Box(modifier = Modifier.padding(horizontal = 8.dp)) {
                            TrackRowItem(
                                track = track,
                                isActive = track.videoId == activeVideoId,
                                isBuffering = isBuffering,
                                networkMonitor = networkMonitor,
                                onPlay = { onPlayTrack(track, syncedSongs) },
                                onAddQueue = { onEnqueueTrack(track) },
                                onMore = { onTrackMore(track) },
                            )
                        }
                    }
                }
            }

            LibraryTab.DOWNLOADS -> {
                if (downloadedTracks.isEmpty()) {
                    item {
                        EmptyLibraryNotice(
                            title = "No downloads yet",
                            body = "Download songs from the menu to play offline.",
                        )
                    }
                } else {
                    item(key = "dl-bar") {
                        Column(
                            modifier = Modifier.padding(horizontal = 16.dp),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = "${downloadedTracks.size} downloaded song${if (downloadedTracks.size == 1) "" else "s"}",
                                    color = palette.textMuted,
                                    fontSize = 13.sp,
                                    fontWeight = FontWeight.Medium,
                                )
                                FrostedPillButton(
                                    text = "Clear",
                                    leadingIcon = Icons.Rounded.DeleteOutline,
                                    compact = true,
                                    onClick = onClearDownloads,
                                )
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                FrostedPillButton(
                                    text = "Play All",
                                    leadingIcon = Icons.Rounded.PlayArrow,
                                    primary = true,
                                    modifier = Modifier.weight(1f),
                                    onClick = { onPlayTrack(downloadedTracks.first(), downloadedTracks) },
                                )
                                FrostedPillButton(
                                    text = "Shuffle",
                                    leadingIcon = Icons.Rounded.Shuffle,
                                    modifier = Modifier.weight(1f),
                                    onClick = {
                                        val sh = downloadedTracks.shuffled()
                                        onPlayTrack(sh.first(), sh)
                                    },
                                )
                            }
                        }
                    }
                    items(downloadedTracks, key = { "ld_${it.videoId}" }) { track ->
                        Row(
                            modifier = Modifier.padding(start = 8.dp, end = 8.dp),
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Box(modifier = Modifier.weight(1f)) {
                                TrackRowItem(
                                    track = track,
                                    isActive = track.videoId == activeVideoId,
                                    isBuffering = isBuffering,
                                    networkMonitor = networkMonitor,
                                    onPlay = { onPlayTrack(track, downloadedTracks) },
                                    onAddQueue = { onEnqueueTrack(track) },
                                    onMore = { onTrackMore(track) },
                                )
                            }
                            IconButton(
                                onClick = { onRemoveDownload(track.videoId) },
                                modifier = Modifier.size(34.dp),
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.DeleteOutline,
                                    contentDescription = "Remove download",
                                    tint = palette.textMuted,
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                        }
                    }
                }
            }

            LibraryTab.ALBUMS -> {
                if (config.savedAlbums.isEmpty()) {
                    item { EmptyLibraryNotice("No saved albums", "Open any album and tap Save to keep it here.") }
                } else {
                    items(config.savedAlbums.chunked(cols)) { row ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp),
                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                        ) {
                            row.forEach { card ->
                                MediaGridCard(card, networkMonitor, onClick = { onOpenCard(card) }, modifier = Modifier.weight(1f))
                            }
                            repeat(cols - row.size) { Spacer(modifier = Modifier.weight(1f)) }
                        }
                    }
                }
            }

            LibraryTab.ARTISTS -> {
                if (config.followedArtists.isEmpty()) {
                    item { EmptyLibraryNotice("No followed artists", "Follow any artist to quickly jump into their releases.") }
                } else {
                    items(config.followedArtists.chunked(cols)) { row ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp),
                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                        ) {
                            row.forEach { card ->
                                MediaGridCard(card, networkMonitor, onClick = { onOpenCard(card) }, modifier = Modifier.weight(1f))
                            }
                            repeat(cols - row.size) { Spacer(modifier = Modifier.weight(1f)) }
                        }
                    }
                }
            }

            LibraryTab.PODCASTS -> {
                if (config.savedPodcasts.isEmpty()) {
                    item { EmptyLibraryNotice("No saved podcasts", "Search for podcasts and save shows to resume episodes.") }
                } else {
                    items(config.savedPodcasts.chunked(cols)) { row ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .padding(horizontal = 16.dp),
                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                        ) {
                            row.forEach { card ->
                                MediaGridCard(card, networkMonitor, onClick = { onOpenCard(card) }, modifier = Modifier.weight(1f))
                            }
                            repeat(cols - row.size) { Spacer(modifier = Modifier.weight(1f)) }
                        }
                    }
                }
            }

            LibraryTab.RECENT -> {
                if (config.recentlyPlayed.isEmpty()) {
                    item {
                        EmptyLibraryNotice(
                            title = "No history yet",
                            body = "Recently played songs appear here.",
                        )
                    }
                } else {
                    item(key = "rec-bar") {
                        Column(
                            modifier = Modifier.padding(horizontal = 16.dp),
                            verticalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(
                                    text = "${config.recentlyPlayed.size} song${if (config.recentlyPlayed.size == 1) "" else "s"}",
                                    color = palette.textMuted,
                                    fontSize = 13.sp,
                                    fontWeight = FontWeight.Medium,
                                )
                                FrostedPillButton(
                                    text = "Clear All",
                                    leadingIcon = Icons.Rounded.DeleteOutline,
                                    compact = true,
                                    onClick = onClearRecent,
                                )
                            }
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(10.dp),
                            ) {
                                FrostedPillButton(
                                    text = "Play All",
                                    leadingIcon = Icons.Rounded.PlayArrow,
                                    primary = true,
                                    modifier = Modifier.weight(1f),
                                    onClick = { onPlayTrack(config.recentlyPlayed.first(), config.recentlyPlayed) },
                                )
                                FrostedPillButton(
                                    text = "Shuffle",
                                    leadingIcon = Icons.Rounded.Shuffle,
                                    modifier = Modifier.weight(1f),
                                    onClick = {
                                        val sh = config.recentlyPlayed.shuffled()
                                        onPlayTrack(sh.first(), sh)
                                    },
                                )
                            }
                        }
                    }
                    items(config.recentlyPlayed, key = { "lr_${it.videoId}" }) { track ->
                        Box(modifier = Modifier.padding(horizontal = 8.dp)) {
                            TrackRowItem(
                                track = track,
                                isActive = track.videoId == activeVideoId,
                                isBuffering = isBuffering,
                                networkMonitor = networkMonitor,
                                onPlay = { onPlayTrack(track, config.recentlyPlayed) },
                                onAddQueue = { onEnqueueTrack(track) },
                                onMore = { onTrackMore(track) },
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun EmptyLibraryNotice(
    title: String,
    body: String,
    ctaText: String? = null,
    onCta: (() -> Unit)? = null,
) {
    val palette = currentGlassPalette()
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 16.dp)
            .clip(RoundedCornerShape(20.dp))
            .background(palette.cardBg)
            .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(20.dp))
            .padding(22.dp),
        horizontalAlignment = Alignment.Start,
        verticalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        Icon(
            imageVector = Icons.Rounded.LibraryMusic,
            contentDescription = null,
            tint = ResonaWaveMint,
            modifier = Modifier.size(24.dp),
        )
        Text(title, color = palette.textPrimary, fontSize = 17.sp, fontWeight = FontWeight.Bold)
        Text(body, color = palette.textMuted, fontSize = 13.sp, lineHeight = 19.sp)
        if (ctaText != null && onCta != null) {
            Spacer(modifier = Modifier.height(4.dp))
            FrostedPillButton(text = ctaText, primary = true, onClick = onCta)
        }
    }
}

@Composable
fun LikedSongsScreen(
    likedTracks: List<TrackItem>,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
) {
    val palette = currentGlassPalette()
    var filter by remember { mutableStateOf("") }
    val filtered = remember(likedTracks, filter) {
        val q = filter.trim()
        if (q.isEmpty()) likedTracks
        else likedTracks.filter { it.title.contains(q, true) || it.artistLine().contains(q, true) }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 6.dp, bottom = bottomPadding + 18.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item(key = "liked-hero") {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp)
                    .clip(RoundedCornerShape(22.dp))
                    .background(
                        Brush.verticalGradient(
                            listOf(ResonaWaveMint.copy(alpha = 0.24f), palette.cardBg),
                        ),
                    )
                    .border(0.8.dp, palette.specularBorder, RoundedCornerShape(22.dp))
                    .padding(20.dp),
            ) {
                Column(verticalArrangement = Arrangement.spacedBy(14.dp)) {
                    Row(
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(58.dp)
                                .clip(RoundedCornerShape(16.dp))
                                .background(palette.ctaBg),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = Icons.Rounded.Favorite,
                                contentDescription = null,
                                tint = ResonaWaveMint,
                                modifier = Modifier.size(30.dp),
                            )
                        }
                        Column {
                            Text("Liked Songs", color = palette.textPrimary, fontSize = 24.sp, fontWeight = FontWeight.ExtraBold)
                            Text(
                                text = "${likedTracks.size} favorite track${if (likedTracks.size == 1) "" else "s"} on device",
                                color = palette.textMuted,
                                fontSize = 13.sp,
                            )
                        }
                    }

                    if (likedTracks.isNotEmpty()) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            FrostedPillButton(
                                text = "Play All",
                                leadingIcon = Icons.Rounded.PlayArrow,
                                primary = true,
                                modifier = Modifier.weight(1f),
                                onClick = { onPlayTrack(likedTracks.first(), likedTracks) },
                            )
                            FrostedPillButton(
                                text = "Shuffle",
                                leadingIcon = Icons.Rounded.Shuffle,
                                modifier = Modifier.weight(1f),
                                onClick = {
                                    val shuffled = likedTracks.shuffled()
                                    onPlayTrack(shuffled.first(), shuffled)
                                },
                            )
                        }
                    }
                }
            }
        }

        if (likedTracks.isNotEmpty()) {
            item(key = "liked-filter") {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp)
                        .height(42.dp)
                        .clip(RoundedCornerShape(14.dp))
                        .background(palette.pillBg)
                        .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(14.dp))
                        .padding(horizontal = 12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Icon(Icons.Rounded.Search, contentDescription = null, tint = palette.textMuted, modifier = Modifier.size(18.dp))
                    Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) {
                        if (filter.isEmpty()) Text("Find in Liked Songs...", color = palette.textMuted, fontSize = 13.5.sp)
                        BasicTextField(
                            value = filter,
                            onValueChange = { filter = it },
                            singleLine = true,
                            textStyle = TextStyle(color = palette.textPrimary, fontSize = 13.5.sp),
                            cursorBrush = SolidColor(ResonaWaveMint),
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                    if (filter.isNotEmpty()) {
                        IconButton(onClick = { filter = "" }, modifier = Modifier.size(26.dp)) {
                            Icon(Icons.Rounded.Close, contentDescription = "Clear", tint = palette.textMuted, modifier = Modifier.size(16.dp))
                        }
                    }
                }
            }
        }

        if (filtered.isEmpty()) {
            item(key = "liked-empty") {
                EmptyLibraryNotice(
                    title = if (likedTracks.isEmpty()) "No liked songs yet" else "No matches",
                    body = if (likedTracks.isEmpty()) "Liked songs appear here." else "Try another search term.",
                )
            }
        } else {
            items(filtered, key = { "lk_${it.videoId}" }) { track ->
                Box(modifier = Modifier.padding(horizontal = 8.dp)) {
                    TrackRowItem(
                        track = track,
                        isActive = track.videoId == activeVideoId,
                        isBuffering = isBuffering,
                        networkMonitor = networkMonitor,
                        onPlay = { onPlayTrack(track, filtered) },
                        onAddQueue = { onEnqueueTrack(track) },
                        onMore = { onTrackMore(track) },
                    )
                }
            }
        }
    }
}

@Composable
fun HistoryScreen(
    recentTracks: List<TrackItem>,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onBack: () -> Unit,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
    onClearHistory: () -> Unit,
) {
    val palette = currentGlassPalette()
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 8.dp, bottom = bottomPadding + 18.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item(key = "hist-top") {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(horizontal = 16.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                PageBackPill(onBack = onBack)
                if (recentTracks.isNotEmpty()) {
                    FrostedPillButton(
                        text = "Clear All",
                        leadingIcon = Icons.Rounded.DeleteOutline,
                        compact = true,
                        onClick = onClearHistory,
                    )
                }
            }
        }

        item(key = "hist-hdr") {
            Column(
                modifier = Modifier.padding(horizontal = 16.dp),
                verticalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                Text(
                    text = "Listening History",
                    color = palette.textPrimary,
                    fontSize = 26.sp,
                    fontWeight = FontWeight.ExtraBold,
                )
                Text(
                    text = "${recentTracks.size} song${if (recentTracks.size == 1) "" else "s"}",
                    color = palette.textMuted,
                    fontSize = 13.sp,
                )
                if (recentTracks.isNotEmpty()) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        FrostedPillButton(
                            text = "Play All",
                            leadingIcon = Icons.Rounded.PlayArrow,
                            primary = true,
                            modifier = Modifier.weight(1f),
                            onClick = { onPlayTrack(recentTracks.first(), recentTracks) },
                        )
                        FrostedPillButton(
                            text = "Shuffle",
                            leadingIcon = Icons.Rounded.Shuffle,
                            modifier = Modifier.weight(1f),
                            onClick = {
                                val sh = recentTracks.shuffled()
                                onPlayTrack(sh.first(), sh)
                            },
                        )
                    }
                }
            }
        }

        if (recentTracks.isEmpty()) {
            item(key = "hist-empty") {
                EmptyLibraryNotice(
                    title = "No history yet",
                    body = "Recently played songs appear here.",
                )
            }
        } else {
            items(recentTracks, key = { "hist_${it.videoId}" }) { track ->
                Box(modifier = Modifier.padding(horizontal = 8.dp)) {
                    TrackRowItem(
                        track = track,
                        isActive = track.videoId == activeVideoId,
                        isBuffering = isBuffering,
                        networkMonitor = networkMonitor,
                        onPlay = { onPlayTrack(track, recentTracks) },
                        onAddQueue = { onEnqueueTrack(track) },
                        onMore = { onTrackMore(track) },
                    )
                }
            }
        }
    }
}
