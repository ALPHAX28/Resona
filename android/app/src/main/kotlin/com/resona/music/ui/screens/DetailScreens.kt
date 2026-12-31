package com.resona.music.ui.screens

import androidx.compose.foundation.background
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
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.border
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.Bookmark
import androidx.compose.material.icons.rounded.BookmarkBorder
import androidx.compose.material.icons.rounded.Check
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.PersonAdd
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Radio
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
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.AlbumDetailData
import com.resona.music.model.ArtistDetailData
import com.resona.music.model.ArtistRef
import com.resona.music.model.MediaCardItem
import com.resona.music.model.PlaylistDetailData
import com.resona.music.model.PodcastDetailData
import com.resona.music.model.TrackItem
import com.resona.music.ui.components.FrostedPillButton
import com.resona.music.ui.components.GlassCard
import com.resona.music.ui.components.MediaGridCard
import com.resona.music.ui.components.PageBackPill
import com.resona.music.ui.components.ResonaArtwork
import com.resona.music.ui.components.ShimmerBox
import com.resona.music.ui.components.TrackRowItem
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette

@Composable
fun ArtistScreen(
    artist: ArtistDetailData?,
    isLoading: Boolean,
    isFollowed: Boolean,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onBack: () -> Unit,
    onToggleFollow: (ArtistDetailData) -> Unit,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
    onOpenCard: (MediaCardItem) -> Unit,
) {
    val palette = currentGlassPalette()
    var bioExpanded by remember { mutableStateOf(false) }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(bottom = bottomPadding + 16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        if (artist == null && isLoading) {
            item {
                Column(modifier = Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    PageBackPill(onBack = onBack)
                    ShimmerBox(modifier = Modifier.fillMaxWidth().height(230.dp), shape = RoundedCornerShape(22.dp), showSpinner = true)
                    repeat(4) { ShimmerBox(modifier = Modifier.fillMaxWidth().height(58.dp)) }
                }
            }
            return@LazyColumn
        }

        val data = artist ?: return@LazyColumn

        item(key = "art-hero") {
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(290.dp),
            ) {
                ResonaArtwork(
                    url = data.thumbnailUrl,
                    contentDescription = data.name,
                    cornerRadius = 0.dp,
                    networkMonitor = networkMonitor,
                    targetSizePx = 1080,
                    modifier = Modifier.fillMaxSize(),
                )
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .background(
                            Brush.verticalGradient(
                                0f to palette.canvasObsidian.copy(alpha = 0.35f),
                                0.5f to palette.canvasObsidian.copy(alpha = 0.72f),
                                1f to palette.canvasObsidian,
                            ),
                        ),
                )
                PageBackPill(
                    onBack = onBack,
                    modifier = Modifier
                        .align(Alignment.TopStart)
                        .padding(16.dp),
                )
                Column(
                    modifier = Modifier
                        .align(Alignment.BottomStart)
                        .fillMaxWidth()
                        .padding(18.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Text(data.name, color = Color.White, fontSize = 30.sp, fontWeight = FontWeight.ExtraBold, maxLines = 2)
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        if (data.topSongs.isNotEmpty()) {
                            FrostedPillButton(
                                text = "Play Radio",
                                leadingIcon = Icons.Rounded.Radio,
                                primary = true,
                                onClick = { onPlayTrack(data.topSongs.first(), data.topSongs) },
                            )
                            FrostedPillButton(
                                text = "Shuffle",
                                leadingIcon = Icons.Rounded.Shuffle,
                                onClick = {
                                    val sh = data.topSongs.shuffled()
                                    onPlayTrack(sh.first(), sh)
                                },
                            )
                        }
                        FrostedPillButton(
                            text = if (isFollowed) "Following" else "Follow",
                            leadingIcon = if (isFollowed) Icons.Rounded.Check else Icons.Rounded.PersonAdd,
                            onClick = { onToggleFollow(data) },
                        )
                    }
                }
            }
        }

        if (!data.description.isNullOrBlank()) {
            item(key = "art-bio") {
                GlassCard(
                    modifier = Modifier.padding(horizontal = 16.dp),
                    onClick = { bioExpanded = !bioExpanded },
                ) {
                    Column(modifier = Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text("About Artist", color = palette.textPrimary, fontSize = 14.5.sp, fontWeight = FontWeight.Bold)
                        Text(
                            text = data.description,
                            color = palette.textMuted,
                            fontSize = 13.sp,
                            lineHeight = 19.sp,
                            maxLines = if (bioExpanded) Int.MAX_VALUE else 3,
                            overflow = TextOverflow.Ellipsis,
                        )
                        Text(
                            text = if (bioExpanded) "Show less" else "Read full bio ›",
                            color = palette.textPrimary,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                    }
                }
            }
        }

        if (data.topSongs.isNotEmpty()) {
            item(key = "art-songs-hdr") {
                Text(
                    text = "Top Songs",
                    color = palette.textPrimary,
                    fontSize = 18.sp,
                    fontWeight = FontWeight.Bold,
                    modifier = Modifier.padding(horizontal = 18.dp),
                )
            }
            itemsIndexed(data.topSongs, key = { idx, t -> "at_${idx}_${t.videoId}" }) { idx, track ->
                Box(modifier = Modifier.padding(horizontal = 16.dp)) {
                    TrackRowItem(
                        track = track,
                        indexNumber = idx + 1,
                        isActive = track.videoId == activeVideoId,
                        isBuffering = isBuffering,
                        networkMonitor = networkMonitor,
                        onPlay = { onPlayTrack(track, data.topSongs) },
                        onAddQueue = { onEnqueueTrack(track) },
                        onMore = { onTrackMore(track) },
                    )
                }
            }
        }

        if (data.albums.isNotEmpty()) {
            item(key = "art-albums") {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Albums", color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(horizontal = 18.dp))
                    LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        items(data.albums, key = { "aa_${it.id}" }) { card ->
                            MediaGridCard(card, networkMonitor, onClick = { onOpenCard(card) }, modifier = Modifier.width(146.dp))
                        }
                    }
                }
            }
        }

        if (data.singles.isNotEmpty()) {
            item(key = "art-singles") {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Singles & EPs", color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(horizontal = 18.dp))
                    LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        items(data.singles, key = { "as_${it.id}" }) { card ->
                            MediaGridCard(card, networkMonitor, onClick = { onOpenCard(card) }, modifier = Modifier.width(146.dp))
                        }
                    }
                }
            }
        }

        if (data.related.isNotEmpty()) {
            item(key = "art-related") {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Fans Also Like", color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold, modifier = Modifier.padding(horizontal = 18.dp))
                    LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        items(data.related, key = { "ar_${it.id}" }) { card ->
                            MediaGridCard(card, networkMonitor, onClick = { onOpenCard(card) }, modifier = Modifier.width(134.dp))
                        }
                    }
                }
            }
        }
    }
}

@Composable
fun AlbumScreen(
    album: AlbumDetailData?,
    isLoading: Boolean,
    isSaved: Boolean,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onBack: () -> Unit,
    onToggleSave: (AlbumDetailData) -> Unit,
    onDownloadAlbum: (AlbumDetailData) -> Unit,
    onOpenArtist: (String) -> Unit,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
) {
    val palette = currentGlassPalette()
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        item { PageBackPill(onBack = onBack) }
        if (album == null && isLoading) {
            item {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    ShimmerBox(modifier = Modifier.size(190.dp).align(Alignment.CenterHorizontally), shape = RoundedCornerShape(20.dp), showSpinner = true)
                    repeat(5) { ShimmerBox(modifier = Modifier.fillMaxWidth().height(58.dp)) }
                }
            }
            return@LazyColumn
        }
        val data = album ?: return@LazyColumn
        val releaseType = data.releaseTypeLabel()
        val isSingle = data.isSingleTrack()
        val metaLine = buildList {
            data.year?.takeIf { it.isNotBlank() }?.let { add(it) }
            if (!isSingle && data.tracks.isNotEmpty()) {
                add("${data.tracks.size} songs")
            }
            data.duration?.takeIf { it.isNotBlank() }?.let { add(it) }
        }.joinToString(" · ")

        item(key = "alb-hdr") {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(24.dp))
                    .background(
                        Brush.verticalGradient(
                            listOf(palette.accent.copy(alpha = 0.24f), palette.cardBg),
                        ),
                    )
                    .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(24.dp))
                    .padding(horizontal = 18.dp, vertical = 20.dp),
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                ResonaArtwork(
                    url = data.thumbnailUrl,
                    contentDescription = data.title,
                    cornerRadius = 20.dp,
                    networkMonitor = networkMonitor,
                    targetSizePx = 600,
                    modifier = Modifier.size(214.dp),
                )

                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    if (!isSingle) {
                        Box(
                            modifier = Modifier
                                .clip(RoundedCornerShape(999.dp))
                                .background(palette.accent.copy(alpha = 0.22f))
                                .border(0.8.dp, palette.accent.copy(alpha = 0.45f), RoundedCornerShape(999.dp))
                                .padding(horizontal = 10.dp, vertical = 3.dp),
                        ) {
                            Text(
                                text = releaseType.uppercase(),
                                color = palette.textPrimary,
                                fontSize = 10.5.sp,
                                fontWeight = FontWeight.ExtraBold,
                                letterSpacing = 0.8.sp,
                            )
                        }
                    }
                    if (metaLine.isNotBlank()) {
                        Text(
                            text = metaLine,
                            color = palette.textMuted,
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Medium,
                        )
                    }
                }

                Text(
                    text = data.title,
                    color = palette.textPrimary,
                    fontSize = 22.sp,
                    fontWeight = FontWeight.ExtraBold,
                    textAlign = TextAlign.Center,
                    maxLines = 2,
                    overflow = TextOverflow.Ellipsis,
                )

                if (isSingle) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        if (data.tracks.isNotEmpty()) {
                            FrostedPillButton(
                                text = "Play",
                                leadingIcon = Icons.Rounded.PlayArrow,
                                primary = true,
                                modifier = Modifier.weight(1f),
                            ) {
                                onPlayTrack(data.tracks.first(), data.tracks)
                            }
                        }
                        FrostedPillButton(
                            text = if (isSaved) "Saved" else "Save",
                            leadingIcon = if (isSaved) Icons.Rounded.Bookmark else Icons.Rounded.BookmarkBorder,
                            compact = true,
                            onClick = { onToggleSave(data) },
                        )
                        if (data.tracks.isNotEmpty()) {
                            FrostedPillButton(
                                text = "Download",
                                leadingIcon = Icons.Rounded.Download,
                                compact = true,
                                onClick = { onDownloadAlbum(data) },
                            )
                        }
                    }
                } else {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        if (data.tracks.isNotEmpty()) {
                            FrostedPillButton("Play", leadingIcon = Icons.Rounded.PlayArrow, primary = true, modifier = Modifier.weight(1f)) {
                                onPlayTrack(data.tracks.first(), data.tracks)
                            }
                            FrostedPillButton("Shuffle", leadingIcon = Icons.Rounded.Shuffle, modifier = Modifier.weight(1f)) {
                                val sh = data.tracks.shuffled()
                                onPlayTrack(sh.first(), sh)
                            }
                        }
                        FrostedPillButton(
                            text = if (isSaved) "Saved" else "Save",
                            leadingIcon = if (isSaved) Icons.Rounded.Bookmark else Icons.Rounded.BookmarkBorder,
                            onClick = { onToggleSave(data) },
                        )
                    }
                    if (data.tracks.isNotEmpty()) {
                        FrostedPillButton(
                            text = data.downloadButtonLabel(),
                            leadingIcon = Icons.Rounded.Download,
                            onClick = { onDownloadAlbum(data) },
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                }
            }
        }
        if (data.tracks.isNotEmpty()) {
            item(key = "alb-tracks-hdr") {
                Text(
                    text = if (isSingle) "Track" else "Tracks · ${data.tracks.size}",
                    color = palette.textMuted,
                    fontSize = 12.5.sp,
                    fontWeight = FontWeight.Bold,
                    letterSpacing = 0.4.sp,
                    modifier = Modifier.padding(horizontal = 4.dp),
                )
            }
        }
        itemsIndexed(data.tracks, key = { i, t -> "abt_${i}_${t.videoId}" }) { idx, track ->
            TrackRowItem(
                track = track,
                indexNumber = if (isSingle) null else idx + 1,
                isActive = track.videoId == activeVideoId,
                isBuffering = isBuffering,
                networkMonitor = networkMonitor,
                onPlay = { onPlayTrack(track, data.tracks) },
                onAddQueue = { onEnqueueTrack(track) },
                onMore = { onTrackMore(track) },
            )
        }
        item { Spacer(modifier = Modifier.height(bottomPadding)) }
    }
}

@Composable
fun PlaylistScreen(
    playlist: PlaylistDetailData?,
    isLoading: Boolean,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onBack: () -> Unit,
    onDeleteLocalPlaylist: (String) -> Unit,
    onRemoveLocalTrack: (String, String) -> Unit,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
) {
    val palette = currentGlassPalette()
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item { PageBackPill(onBack = onBack) }
        if (playlist == null && isLoading) {
            item {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    ShimmerBox(modifier = Modifier.fillMaxWidth().height(140.dp), showSpinner = true)
                    repeat(5) { ShimmerBox(modifier = Modifier.fillMaxWidth().height(58.dp)) }
                }
            }
            return@LazyColumn
        }
        val data = playlist ?: return@LazyColumn
        item(key = "pl-hdr") {
            GlassCard {
                Column(modifier = Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                        ResonaArtwork(
                            url = data.thumbnailUrl,
                            contentDescription = data.title,
                            cornerRadius = 16.dp,
                            networkMonitor = networkMonitor,
                            modifier = Modifier.size(86.dp),
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            Text(data.title, color = palette.textPrimary, fontSize = 20.sp, fontWeight = FontWeight.ExtraBold)
                            Text(
                                "${data.author ?: "Playlist"} · ${data.tracks.size} songs",
                                color = palette.textMuted,
                                fontSize = 12.5.sp,
                            )
                            data.description?.takeIf { it.isNotBlank() }?.let {
                                Text(it, color = palette.textMuted, fontSize = 12.sp, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            }
                        }
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        if (data.tracks.isNotEmpty()) {
                            FrostedPillButton("Play All", leadingIcon = Icons.Rounded.PlayArrow, primary = true) {
                                onPlayTrack(data.tracks.first(), data.tracks)
                            }
                            FrostedPillButton("Shuffle", leadingIcon = Icons.Rounded.Shuffle) {
                                val sh = data.tracks.shuffled()
                                onPlayTrack(sh.first(), sh)
                            }
                        }
                        if (data.owned) {
                            FrostedPillButton("Delete", leadingIcon = Icons.Rounded.DeleteOutline) {
                                onDeleteLocalPlaylist(data.id)
                            }
                        }
                    }
                }
            }
        }
        itemsIndexed(data.tracks, key = { i, t -> "plt_${i}_${t.videoId}" }) { idx, track ->
            Row(verticalAlignment = Alignment.CenterVertically) {
                Box(modifier = Modifier.weight(1f)) {
                    TrackRowItem(
                        track = track,
                        indexNumber = idx + 1,
                        isActive = track.videoId == activeVideoId,
                        isBuffering = isBuffering,
                        networkMonitor = networkMonitor,
                        onPlay = { onPlayTrack(track, data.tracks) },
                        onAddQueue = { onEnqueueTrack(track) },
                        onMore = { onTrackMore(track) },
                    )
                }
                if (data.owned) {
                    IconButton(onClick = { onRemoveLocalTrack(data.id, track.videoId) }, modifier = Modifier.size(34.dp)) {
                        Icon(Icons.Rounded.DeleteOutline, contentDescription = "Remove from playlist", tint = palette.danger, modifier = Modifier.size(18.dp))
                    }
                }
            }
        }
        item { Spacer(modifier = Modifier.height(bottomPadding)) }
    }
}

@Composable
fun PodcastScreen(
    podcast: PodcastDetailData?,
    isLoading: Boolean,
    isSaved: Boolean,
    episodeProgress: Map<String, Long>,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onBack: () -> Unit,
    onToggleSave: (PodcastDetailData) -> Unit,
    onPlayEpisode: (TrackItem, List<TrackItem>) -> Unit,
    onEnqueueEpisode: (TrackItem) -> Unit,
) {
    val palette = currentGlassPalette()
    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(horizontal = 16.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        item { PageBackPill(onBack = onBack) }
        if (podcast == null && isLoading) {
            item {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    ShimmerBox(modifier = Modifier.fillMaxWidth().height(140.dp), showSpinner = true)
                    repeat(4) { ShimmerBox(modifier = Modifier.fillMaxWidth().height(90.dp)) }
                }
            }
            return@LazyColumn
        }
        val data = podcast ?: return@LazyColumn
        val epTracks = data.episodes.map { ep ->
            TrackItem(
                videoId = ep.videoId,
                title = ep.title,
                artists = listOf(ArtistRef(name = data.author ?: data.title)),
                duration = ep.duration,
                durationSeconds = ep.durationSeconds,
                thumbnailUrl = ep.thumbnailUrl ?: data.thumbnailUrl,
                resultType = "podcast",
            )
        }

        item(key = "pod-hdr") {
            GlassCard {
                Column(modifier = Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                        ResonaArtwork(
                            url = data.thumbnailUrl,
                            contentDescription = data.title,
                            cornerRadius = 18.dp,
                            networkMonitor = networkMonitor,
                            modifier = Modifier.size(84.dp),
                        )
                        Column(modifier = Modifier.weight(1f)) {
                            Text(data.title, color = palette.textPrimary, fontSize = 19.sp, fontWeight = FontWeight.ExtraBold)
                            data.author?.let { Text(it, color = palette.textMuted, fontSize = 13.sp) }
                        }
                    }
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        if (epTracks.isNotEmpty()) {
                            FrostedPillButton("Latest Episode", leadingIcon = Icons.Rounded.PlayArrow, primary = true) {
                                onPlayEpisode(epTracks.first(), epTracks)
                            }
                        }
                        FrostedPillButton(
                            text = if (isSaved) "Following" else "Follow",
                            leadingIcon = if (isSaved) Icons.Rounded.Check else Icons.Rounded.BookmarkBorder,
                            onClick = { onToggleSave(data) },
                        )
                    }
                }
            }
        }

        itemsIndexed(data.episodes, key = { i, ep -> "ep_${i}_${ep.videoId}" }) { idx, ep ->
            val track = epTracks[idx]
            val progSecs = episodeProgress[ep.videoId] ?: ep.playedSeconds
            GlassCard(onClick = { onPlayEpisode(track, epTracks) }) {
                Column(modifier = Modifier.fillMaxWidth().padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
                        Column(modifier = Modifier.weight(1f)) {
                            Text(ep.title, color = palette.textPrimary, fontSize = 14.5.sp, fontWeight = FontWeight.Bold, maxLines = 2, overflow = TextOverflow.Ellipsis)
                            Text(
                                listOfNotNull(ep.date, ep.duration).joinToString(" · "),
                                color = palette.textMuted,
                                fontSize = 11.5.sp,
                            )
                        }
                        Row {
                            IconButton(onClick = { onEnqueueEpisode(track) }, modifier = Modifier.size(34.dp)) {
                                Icon(Icons.AutoMirrored.Rounded.PlaylistAdd, contentDescription = "Queue", tint = palette.textMuted)
                            }
                            IconButton(onClick = { onPlayEpisode(track, epTracks) }, modifier = Modifier.size(34.dp)) {
                                Icon(Icons.Rounded.PlayArrow, contentDescription = "Play episode", tint = palette.textPrimary)
                            }
                        }
                    }
                    ep.description?.takeIf { it.isNotBlank() }?.let {
                        Text(it, color = palette.textMuted, fontSize = 12.sp, maxLines = 2, overflow = TextOverflow.Ellipsis)
                    }
                    if (progSecs > 0L) {
                        Box(modifier = Modifier.fillMaxWidth().height(3.dp).clip(RoundedCornerShape(2.dp)).background(palette.pillBg)) {
                            Box(modifier = Modifier.fillMaxWidth(0.45f).height(3.dp).background(ResonaWaveMint))
                        }
                    }
                }
            }
        }
        item { Spacer(modifier = Modifier.height(bottomPadding)) }
    }
}
