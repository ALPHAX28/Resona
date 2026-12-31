package com.resona.music.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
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
import androidx.compose.foundation.pager.HorizontalPager
import androidx.compose.foundation.pager.PageSize
import androidx.compose.foundation.pager.rememberPagerState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.PlaylistAdd
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.CenterFocusStrong
import androidx.compose.material.icons.rounded.DirectionsCar
import androidx.compose.material.icons.rounded.DirectionsRun
import androidx.compose.material.icons.rounded.Explore
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Headphones
import androidx.compose.material.icons.rounded.LocalFireDepartment
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.NightsStay
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Refresh
import androidx.compose.material.icons.rounded.Waves
import androidx.compose.material3.Icon
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.ArtistRef
import com.resona.music.model.CatalogShelf
import com.resona.music.model.MediaCardItem
import com.resona.music.model.TrackItem
import com.resona.music.ui.components.FrostedPillButton
import com.resona.music.ui.components.MediaGridCard
import com.resona.music.ui.components.ResonaArtwork
import com.resona.music.ui.components.horizontalEdgeFade
import com.resona.music.ui.components.ShimmerBox
import com.resona.music.ui.components.TrackRowItem
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette
import kotlinx.coroutines.delay

/**
 * Pure standalone Mobile Home UI:
 * 1. Vibe / Mood quick-filter chips at top
 * 2. Spotify-style 2-column Speed Dial tiles when Recently Played exists
 * 3. YouTube Music-style Horizontal 4-track "Quick Picks" swipe pager
 * 4. Editorial Full-Bleed Spotlight Carousel
 * 5. Borderless large square album/playlist carousels
 */
@Composable
fun HomeScreen(
    shelves: List<CatalogShelf>,
    recentlyPlayed: List<TrackItem>,
    isLoading: Boolean,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onRetryHome: () -> Unit,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
    onOpenCard: (MediaCardItem) -> Unit,
    onEnqueueCard: (MediaCardItem) -> Unit,
    onQuickMoodSearch: (String) -> Unit,
    onViewAllRecent: () -> Unit,
) {
    val palette = currentGlassPalette()
    // Rotate Spotlight selection deterministically once per calendar day
    val spotlightCards = remember(shelves) {
        val pool = shelves.flatMap { it.items }
            .filter { !it.thumbnailUrl.isNullOrBlank() && (it.videoId != null || it.browseId != null) }
            .distinctBy { it.id }
        if (pool.size <= 6) pool
        else {
            val daySeed = (System.currentTimeMillis() / 86_400_000L).toInt()
            val offset = ((daySeed % pool.size) + pool.size) % pool.size
            (pool.drop(offset) + pool.take(offset)).take(6)
        }
    }

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 6.dp, bottom = bottomPadding + 18.dp),
        verticalArrangement = Arrangement.spacedBy(22.dp),
    ) {
        // 1. Mobile Vibe Filter Strip (Resona Signature Aurora Glass Capsules)
        item(key = "home-mood-strip") {
            val vibes = remember {
                listOf(
                    Triple("Energize", Icons.Rounded.GraphicEq, Color(0xFFF59E0B)),
                    Triple("Relax", Icons.Rounded.Waves, Color(0xFF10B981)),
                    Triple("Workout", Icons.Rounded.DirectionsRun, Color(0xFFF43F5E)),
                    Triple("Focus", Icons.Rounded.CenterFocusStrong, Color(0xFF818CF8)),
                    Triple("Chill", Icons.Rounded.Headphones, Color(0xFF38BDF8)),
                    Triple("Commute", Icons.Rounded.Explore, Color(0xFFA78BFA)),
                    Triple("Late Night", Icons.Rounded.NightsStay, Color(0xFFE879F9)),
                )
            }
            val vibeScroll = rememberScrollState()
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .horizontalEdgeFade(vibeScroll, fadeWidth = 22.dp)
                    .horizontalScroll(vibeScroll),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Spacer(modifier = Modifier.width(6.dp))
                vibes.forEach { (label, icon, tint) ->
                    val surfaceBrush = Brush.horizontalGradient(
                        listOf(
                            tint.copy(alpha = if (palette.isDark) 0.22f else 0.14f),
                            palette.cardBg.copy(alpha = 0.92f),
                        ),
                    )
                    val borderBrush = Brush.horizontalGradient(
                        listOf(
                            tint.copy(alpha = 0.48f),
                            palette.subtleBorder,
                        ),
                    )
                    val iconTint = lerp(palette.textPrimary, tint, 0.35f)
                    Row(
                        modifier = Modifier
                            .height(40.dp)
                            .clip(CircleShape)
                            .background(surfaceBrush)
                            .border(0.9.dp, borderBrush, CircleShape)
                            .clickable { onQuickMoodSearch(label) }
                            .padding(start = 7.dp, end = 15.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Box(
                            modifier = Modifier
                                .size(26.dp)
                                .clip(CircleShape)
                                .background(tint.copy(alpha = if (palette.isDark) 0.22f else 0.16f)),
                            contentAlignment = Alignment.Center,
                        ) {
                            Icon(
                                imageVector = icon,
                                contentDescription = null,
                                tint = iconTint,
                                modifier = Modifier.size(14.dp),
                            )
                        }
                        Text(
                            text = label,
                            color = palette.textPrimary,
                            fontSize = 13.5.sp,
                            fontWeight = FontWeight.SemiBold,
                        )
                    }
                }
                Spacer(modifier = Modifier.width(6.dp))
            }
        }

        // 2. Spotify-style 2-column Speed Dial Grid for Recently Played (when non-empty)
        if (recentlyPlayed.isNotEmpty()) {
            item(key = "home-speed-dial") {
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
                            text = "Jump back in",
                            color = palette.textPrimary,
                            fontSize = 20.sp,
                            fontWeight = FontWeight.ExtraBold,
                        )
                        Text(
                            text = "History ›",
                            color = palette.textMuted,
                            fontSize = 13.sp,
                            fontWeight = FontWeight.SemiBold,
                            modifier = Modifier
                                .clip(CircleShape)
                                .clickable(onClick = onViewAllRecent)
                                .padding(horizontal = 8.dp, vertical = 4.dp),
                        )
                    }
                    val dialRows = recentlyPlayed.take(6).chunked(2)
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        dialRows.forEach { pair ->
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                pair.forEach { track ->
                                    val active = track.videoId == activeVideoId
                                    Row(
                                        modifier = Modifier
                                            .weight(1f)
                                            .height(56.dp)
                                            .clip(RoundedCornerShape(12.dp))
                                            .background(if (active) palette.pillActiveBg else palette.cardBg)
                                            .border(
                                                0.8.dp,
                                                if (active) ResonaWaveMint.copy(alpha = 0.5f) else palette.subtleBorder,
                                                RoundedCornerShape(12.dp),
                                            )
                                            .clickable { onPlayTrack(track, recentlyPlayed) },
                                        verticalAlignment = Alignment.CenterVertically,
                                    ) {
                                        ResonaArtwork(
                                            url = track.thumbnailUrl,
                                            contentDescription = track.title,
                                            cornerRadius = 10.dp,
                                            networkMonitor = networkMonitor,
                                            modifier = Modifier.size(56.dp),
                                            targetSizePx = 220,
                                        )
                                        Column(
                                            modifier = Modifier
                                                .weight(1f)
                                                .padding(horizontal = 9.dp),
                                            verticalArrangement = Arrangement.spacedBy(2.dp),
                                        ) {
                                            Text(
                                                text = track.title,
                                                color = if (active) ResonaWaveMint else palette.textPrimary,
                                                fontSize = 12.5.sp,
                                                fontWeight = FontWeight.Bold,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                            Text(
                                                text = track.artistLine(),
                                                color = palette.textMuted,
                                                fontSize = 11.sp,
                                                maxLines = 1,
                                                overflow = TextOverflow.Ellipsis,
                                            )
                                        }
                                    }
                                }
                                if (pair.size == 1) Spacer(modifier = Modifier.weight(1f))
                            }
                        }
                    }
                }
            }
        }

        // 3. Loading Skeleton OR Empty Retry Card
        if (shelves.isEmpty() && isLoading) {
            item(key = "home-loading-skeletons") {
                Column(
                    modifier = Modifier.padding(horizontal = 16.dp),
                    verticalArrangement = Arrangement.spacedBy(16.dp),
                ) {
                    ShimmerBox(modifier = Modifier.fillMaxWidth().height(230.dp), shape = RoundedCornerShape(22.dp), showSpinner = true)
                    repeat(4) {
                        ShimmerBox(modifier = Modifier.fillMaxWidth().height(62.dp), shape = RoundedCornerShape(12.dp))
                    }
                }
            }
        } else if (shelves.isEmpty()) {
            item(key = "home-retry") {
                Column(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(horizontal = 16.dp)
                        .clip(RoundedCornerShape(20.dp))
                        .background(palette.cardBg)
                        .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(20.dp))
                        .padding(24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    Text("Unable to load feed", color = palette.textPrimary, fontSize = 17.sp, fontWeight = FontWeight.Bold)
                    Text(
                        "Check your connection and retry.",
                        color = palette.textMuted,
                        fontSize = 13.sp,
                    )
                    FrostedPillButton(
                        text = "Retry Feed",
                        leadingIcon = Icons.Rounded.Refresh,
                        primary = true,
                        onClick = onRetryHome,
                    )
                }
            }
        }

        // 4. Ordered Editorial Flow:
        //    Quick Picks / Song Mixes -> Trending (Ranked) -> Spotlight -> New albums & singles -> Varied Shelves
        val trendingShelf = shelves.firstOrNull {
            it.title.contains("trending", ignoreCase = true) && it.tracks.isNotEmpty()
        }
        val firstMixShelf = shelves.firstOrNull {
            it.tracks.isNotEmpty() && it != trendingShelf
        }
        val newReleasesShelf = shelves.firstOrNull { s ->
            val low = s.title.lowercase()
            s.items.isNotEmpty() && low.contains("new") && (low.contains("album") || low.contains("single") || low.contains("release"))
        }
        val usedTitles = mutableSetOf<String>()
        firstMixShelf?.let { usedTitles += it.title.lowercase() }
        trendingShelf?.let { usedTitles += it.title.lowercase() }
        newReleasesShelf?.let { usedTitles += it.title.lowercase() }

        // Song Mixes / Quick Picks
        if (firstMixShelf != null) {
            item(key = "home-quick-picks") {
                QuickPicksHorizontalPager(
                    title = firstMixShelf.title.ifBlank { "Quick Picks" },
                    subtitle = null,
                    tracks = firstMixShelf.tracks,
                    activeVideoId = activeVideoId,
                    isBuffering = isBuffering,
                    networkMonitor = networkMonitor,
                    onPlayTrack = { t -> onPlayTrack(t, firstMixShelf.tracks) },
                    onPlayAll = { onPlayTrack(firstMixShelf.tracks.first(), firstMixShelf.tracks) },
                    onEnqueueTrack = onEnqueueTrack,
                    onTrackMore = onTrackMore,
                )
            }
        }

        // Trending (directly under Song Mixes, distinct ranked chart layout)
        if (trendingShelf != null) {
            item(key = "home-trending-ranked") {
                TrendingRankedPager(
                    title = trendingShelf.title.ifBlank { "Trending" },
                    tracks = trendingShelf.tracks,
                    activeVideoId = activeVideoId,
                    isBuffering = isBuffering,
                    networkMonitor = networkMonitor,
                    onPlayTrack = { t -> onPlayTrack(t, trendingShelf.tracks) },
                    onPlayAll = { onPlayTrack(trendingShelf.tracks.first(), trendingShelf.tracks) },
                    onEnqueueTrack = onEnqueueTrack,
                    onTrackMore = onTrackMore,
                )
            }
        }

        // 5. Daily Editorial Spotlight Showcase
        if (spotlightCards.isNotEmpty()) {
            item(key = "home-spotlight") {
                MobileSpotlightBanner(
                    cards = spotlightCards,
                    networkMonitor = networkMonitor,
                    onPlayCard = { card ->
                        if (card.videoId != null) {
                            onPlayTrack(
                                TrackItem(
                                    videoId = card.videoId,
                                    title = card.title,
                                    artists = listOf(ArtistRef(card.subtitle.substringBefore("·").trim())),
                                    thumbnailUrl = card.thumbnailUrl,
                                    playlistId = card.playlistId,
                                    resultType = card.kind,
                                ),
                                null,
                            )
                        } else {
                            onOpenCard(card)
                        }
                    },
                    onEnqueueCard = onEnqueueCard,
                )
            }
        }

        // 6. New albums & singles directly below Spotlight
        if (newReleasesShelf != null) {
            item(key = "home-new-releases") {
                Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text(
                        text = newReleasesShelf.title.ifBlank { "New albums & singles" },
                        color = palette.textPrimary,
                        fontSize = 20.sp,
                        fontWeight = FontWeight.ExtraBold,
                        modifier = Modifier.padding(horizontal = 16.dp),
                    )
                    LazyRow(
                        contentPadding = PaddingValues(horizontal = 16.dp),
                        horizontalArrangement = Arrangement.spacedBy(14.dp),
                    ) {
                        items(newReleasesShelf.items, key = { "nr_${it.id}_${it.title}" }) { card ->
                            MediaGridCard(
                                card = card,
                                networkMonitor = networkMonitor,
                                onClick = { onOpenCard(card) },
                                modifier = Modifier.width(156.dp),
                            )
                        }
                    }
                }
            }
        }

        // 6.5. Vibrant Explore-by-Vibe Bento Grid
        item(key = "home-vibe-bento") {
            ExploreByVibeBentoGrid(onSelectMood = onQuickMoodSearch)
        }

        // 7. Remaining varied shelves (Cozy Season, mixes, charts, playlists, artists, extra songs)
        val remainingCardShelves = shelves.filter { it.items.isNotEmpty() && it.title.lowercase() !in usedTitles }
        val remainingTrackShelves = shelves.filter { it.tracks.isNotEmpty() && it.title.lowercase() !in usedTitles }

        remainingCardShelves.forEachIndexed { idx, shelf ->
            item(key = "home-cards-$idx-${shelf.title}") {
                val allArtists = shelf.items.all { it.kind.equals("artist", ignoreCase = true) }
                when {
                    allArtists -> ArtistCircleShelf(
                        title = shelf.title.ifBlank { "Artists" },
                        items = shelf.items,
                        networkMonitor = networkMonitor,
                        onOpenCard = onOpenCard,
                    )
                    idx % 5 == 0 -> CompactTwoRowMixShelf(
                        title = shelf.title.ifBlank { "Curated Mixes" },
                        items = shelf.items,
                        networkMonitor = networkMonitor,
                        onOpenCard = onOpenCard,
                    )
                    idx % 5 == 1 -> MosaicBentoShelf(
                        title = shelf.title.ifBlank { "Curated Picks" },
                        items = shelf.items,
                        networkMonitor = networkMonitor,
                        onOpenCard = onOpenCard,
                    )
                    idx % 5 == 2 -> TallEditorialCardShelf(
                        title = shelf.title.ifBlank { "Featured Picks" },
                        items = shelf.items,
                        networkMonitor = networkMonitor,
                        onOpenCard = onOpenCard,
                    )
                    idx % 5 == 3 -> WidescreenShowcaseShelf(
                        title = shelf.title.ifBlank { "In the Spotlight" },
                        items = shelf.items,
                        networkMonitor = networkMonitor,
                        onOpenCard = onOpenCard,
                    )
                    else -> Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Text(
                            text = shelf.title.ifBlank { "Curated Collections" },
                            color = palette.textPrimary,
                            fontSize = 20.sp,
                            fontWeight = FontWeight.ExtraBold,
                            modifier = Modifier.padding(horizontal = 16.dp),
                        )
                        LazyRow(
                            contentPadding = PaddingValues(horizontal = 16.dp),
                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                        ) {
                            items(shelf.items, key = { "mc_${idx}_${it.id}_${it.title}" }) { card ->
                                MediaGridCard(
                                    card = card,
                                    networkMonitor = networkMonitor,
                                    onClick = { onOpenCard(card) },
                                    modifier = Modifier.width(152.dp),
                                )
                            }
                        }
                    }
                }
            }
        }

        remainingTrackShelves.forEachIndexed { idx, shelf ->
            item(key = "home-tracks-extra-$idx-${shelf.title}") {
                QuickPicksHorizontalPager(
                    title = shelf.title.ifBlank { "More Tracks" },
                    subtitle = null,
                    tracks = shelf.tracks,
                    activeVideoId = activeVideoId,
                    isBuffering = isBuffering,
                    networkMonitor = networkMonitor,
                    onPlayTrack = { t -> onPlayTrack(t, shelf.tracks) },
                    onPlayAll = { onPlayTrack(shelf.tracks.first(), shelf.tracks) },
                    onEnqueueTrack = onEnqueueTrack,
                    onTrackMore = onTrackMore,
                )
            }
        }
    }
}

@Composable
private fun QuickPicksHorizontalPager(
    title: String,
    subtitle: String?,
    tracks: List<TrackItem>,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    onPlayTrack: (TrackItem) -> Unit,
    onPlayAll: () -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
) {
    val palette = currentGlassPalette()
    val pages = remember(tracks) { tracks.chunked(4) }
    val pagerState = rememberPagerState(pageCount = { pages.size })

    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.Bottom,
        ) {
            Column {
                if (!subtitle.isNullOrBlank()) {
                    Text(
                        text = subtitle,
                        color = palette.textMuted,
                        fontSize = 10.5.sp,
                        fontWeight = FontWeight.Bold,
                        letterSpacing = 0.8.sp,
                    )
                }
                Text(
                    text = title,
                    color = palette.textPrimary,
                    fontSize = 20.sp,
                    fontWeight = FontWeight.ExtraBold,
                )
            }
            FrostedPillButton(
                text = "Play all",
                compact = true,
                onClick = onPlayAll,
            )
        }

        HorizontalPager(
            state = pagerState,
            contentPadding = PaddingValues(horizontal = 16.dp),
            pageSpacing = 12.dp,
            pageSize = if (pages.size > 1) PageSize.Fixed(326.dp) else PageSize.Fill,
        ) { pageIdx ->
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                pages[pageIdx].forEach { track ->
                    TrackRowItem(
                        track = track,
                        isActive = track.videoId == activeVideoId,
                        isBuffering = isBuffering,
                        networkMonitor = networkMonitor,
                        onPlay = { onPlayTrack(track) },
                        onAddQueue = { onEnqueueTrack(track) },
                        onMore = { onTrackMore(track) },
                    )
                }
            }
        }
    }
}

@Composable
private fun MobileSpotlightBanner(
    cards: List<MediaCardItem>,
    networkMonitor: NetworkMonitor,
    onPlayCard: (MediaCardItem) -> Unit,
    onEnqueueCard: (MediaCardItem) -> Unit,
) {
    val palette = currentGlassPalette()
    val pagerState = rememberPagerState(pageCount = { cards.size })

    LaunchedEffect(cards.size) {
        if (cards.size > 1) {
            while (true) {
                delay(6500L)
                pagerState.animateScrollToPage((pagerState.currentPage + 1) % cards.size)
            }
        }
    }

    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Text(
            text = "Spotlight",
            color = palette.textPrimary,
            fontSize = 20.sp,
            fontWeight = FontWeight.ExtraBold,
            modifier = Modifier.padding(horizontal = 16.dp),
        )

        HorizontalPager(
            state = pagerState,
            contentPadding = PaddingValues(horizontal = 16.dp),
            pageSpacing = 14.dp,
        ) { idx ->
            val card = cards[idx]
            Box(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(232.dp)
                    .clip(RoundedCornerShape(22.dp))
                    .background(palette.cardBg)
                    .border(0.8.dp, palette.specularBorder, RoundedCornerShape(22.dp))
                    .clickable { onPlayCard(card) },
            ) {
                ResonaArtwork(
                    url = card.thumbnailUrl,
                    contentDescription = card.title,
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
                                0f to Color.Transparent,
                                0.35f to Color(0x6606080E),
                                0.76f to Color(0xDD06080E),
                                1f to Color(0xFA06080E),
                            ),
                        ),
                )
                Column(
                    modifier = Modifier
                        .align(Alignment.BottomStart)
                        .padding(18.dp),
                    verticalArrangement = Arrangement.spacedBy(8.dp),
                ) {
                    Box(
                        modifier = Modifier
                            .clip(CircleShape)
                            .background(Color.White.copy(alpha = 0.16f))
                            .padding(horizontal = 10.dp, vertical = 3.dp),
                    ) {
                        Text(
                            text = "FEATURED PICK",
                            color = Color.White,
                            fontSize = 10.sp,
                            fontWeight = FontWeight.ExtraBold,
                            letterSpacing = 0.8.sp,
                        )
                    }
                    Text(
                        text = card.title,
                        color = Color.White,
                        fontSize = 21.sp,
                        fontWeight = FontWeight.ExtraBold,
                        maxLines = 2,
                        overflow = TextOverflow.Ellipsis,
                    )
                    if (card.subtitle.isNotBlank()) {
                        Text(
                            text = card.subtitle,
                            color = Color.White.copy(alpha = 0.78f),
                            fontSize = 12.5.sp,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis,
                        )
                    }
                    Row(
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        FrostedPillButton(
                            text = "Listen Now",
                            leadingIcon = Icons.Rounded.PlayArrow,
                            primary = true,
                            compact = true,
                            onClick = { onPlayCard(card) },
                        )
                        if (card.videoId != null) {
                            Box(
                                modifier = Modifier
                                    .size(34.dp)
                                    .clip(CircleShape)
                                    .background(Color.White.copy(alpha = 0.16f))
                                    .clickable { onEnqueueCard(card) },
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(
                                    imageVector = Icons.AutoMirrored.Rounded.PlaylistAdd,
                                    contentDescription = "Add to Queue",
                                    tint = Color.White,
                                    modifier = Modifier.size(18.dp),
                                )
                            }
                        }
                    }
                }
            }
        }

        if (cards.size > 1) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(6.dp, Alignment.CenterHorizontally),
            ) {
                cards.indices.forEach { dotIdx ->
                    val active = pagerState.currentPage == dotIdx
                    Box(
                        modifier = Modifier
                            .height(5.dp)
                            .width(if (active) 20.dp else 5.dp)
                            .clip(CircleShape)
                            .background(if (active) palette.textPrimary else palette.textMuted.copy(alpha = 0.35f)),
                    )
                }
            }
        }
    }
}

@Composable
private fun TrendingRankedPager(
    title: String,
    tracks: List<TrackItem>,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    onPlayTrack: (TrackItem) -> Unit,
    onPlayAll: () -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
) {
    val palette = currentGlassPalette()
    val pages = remember(tracks) { tracks.take(16).chunked(4) }
    val pagerState = rememberPagerState(pageCount = { pages.size })

    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(horizontal = 16.dp),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = title,
                color = palette.textPrimary,
                fontSize = 20.sp,
                fontWeight = FontWeight.ExtraBold,
            )
            FrostedPillButton(text = "Play all", compact = true, onClick = onPlayAll)
        }
        HorizontalPager(
            state = pagerState,
            contentPadding = PaddingValues(horizontal = 16.dp),
            pageSpacing = 12.dp,
            pageSize = if (pages.size > 1) PageSize.Fixed(328.dp) else PageSize.Fill,
        ) { pageIdx ->
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(18.dp))
                    .background(palette.cardBg)
                    .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(18.dp))
                    .padding(horizontal = 8.dp, vertical = 6.dp),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                pages[pageIdx].forEachIndexed { rowIdx, track ->
                    val rank = pageIdx * 4 + rowIdx + 1
                    TrackRowItem(
                        track = track,
                        indexNumber = rank,
                        isActive = track.videoId == activeVideoId,
                        isBuffering = isBuffering,
                        networkMonitor = networkMonitor,
                        onPlay = { onPlayTrack(track) },
                        onAddQueue = { onEnqueueTrack(track) },
                        onMore = { onTrackMore(track) },
                    )
                }
            }
        }
    }
}

@Composable
private fun CompactTwoRowMixShelf(
    title: String,
    items: List<MediaCardItem>,
    networkMonitor: NetworkMonitor,
    onOpenCard: (MediaCardItem) -> Unit,
) {
    val palette = currentGlassPalette()
    val cols = remember(items) { items.chunked(2) }
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(
            text = title,
            color = palette.textPrimary,
            fontSize = 20.sp,
            fontWeight = FontWeight.ExtraBold,
            modifier = Modifier.padding(horizontal = 16.dp),
        )
        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            items(cols.size, key = { "mixcol_${title}_$it" }) { colIdx ->
                Column(
                    modifier = Modifier.width(248.dp),
                    verticalArrangement = Arrangement.spacedBy(10.dp),
                ) {
                    cols[colIdx].forEach { card ->
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .height(68.dp)
                                .clip(RoundedCornerShape(14.dp))
                                .background(palette.cardBg)
                                .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(14.dp))
                                .clickable { onOpenCard(card) }
                                .padding(6.dp),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            ResonaArtwork(
                                url = card.thumbnailUrl,
                                contentDescription = card.title,
                                cornerRadius = 10.dp,
                                networkMonitor = networkMonitor,
                                targetSizePx = 220,
                                modifier = Modifier.size(56.dp),
                            )
                            Column(modifier = Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(2.dp)) {
                                Text(
                                    text = card.title,
                                    color = palette.textPrimary,
                                    fontSize = 13.5.sp,
                                    fontWeight = FontWeight.Bold,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                )
                                if (card.subtitle.isNotBlank()) {
                                    Text(
                                        text = card.subtitle,
                                        color = palette.textMuted,
                                        fontSize = 11.5.sp,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                    )
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun TallEditorialCardShelf(
    title: String,
    items: List<MediaCardItem>,
    networkMonitor: NetworkMonitor,
    onOpenCard: (MediaCardItem) -> Unit,
) {
    val palette = currentGlassPalette()
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(
            text = title,
            color = palette.textPrimary,
            fontSize = 20.sp,
            fontWeight = FontWeight.ExtraBold,
            modifier = Modifier.padding(horizontal = 16.dp),
        )
        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            items(items, key = { "tall_${title}_${it.id}_${it.title}" }) { card ->
                Box(
                    modifier = Modifier
                        .width(176.dp)
                        .height(216.dp)
                        .clip(RoundedCornerShape(18.dp))
                        .background(palette.cardBg)
                        .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(18.dp))
                        .clickable { onOpenCard(card) },
                ) {
                    ResonaArtwork(
                        url = card.thumbnailUrl,
                        contentDescription = card.title,
                        cornerRadius = 0.dp,
                        networkMonitor = networkMonitor,
                        targetSizePx = 560,
                        modifier = Modifier.fillMaxSize(),
                    )
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .background(
                                Brush.verticalGradient(
                                    0f to Color.Transparent,
                                    0.45f to Color(0x4006080E),
                                    1f to Color(0xEB06080E),
                                ),
                            ),
                    )
                    Column(
                        modifier = Modifier
                            .align(Alignment.BottomStart)
                            .padding(12.dp),
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        Text(
                            text = card.title,
                            color = Color.White,
                            fontSize = 14.sp,
                            fontWeight = FontWeight.ExtraBold,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                        if (card.subtitle.isNotBlank()) {
                            Text(
                                text = card.subtitle,
                                color = Color.White.copy(alpha = 0.78f),
                                fontSize = 11.5.sp,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun ArtistCircleShelf(
    title: String,
    items: List<MediaCardItem>,
    networkMonitor: NetworkMonitor,
    onOpenCard: (MediaCardItem) -> Unit,
) {
    val palette = currentGlassPalette()
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(
            text = title,
            color = palette.textPrimary,
            fontSize = 20.sp,
            fontWeight = FontWeight.ExtraBold,
            modifier = Modifier.padding(horizontal = 16.dp),
        )
        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            items(items, key = { "art_${title}_${it.id}_${it.title}" }) { card ->
                Column(
                    modifier = Modifier
                        .width(108.dp)
                        .clickable { onOpenCard(card) },
                    horizontalAlignment = Alignment.CenterHorizontally,
                    verticalArrangement = Arrangement.spacedBy(6.dp),
                ) {
                    ResonaArtwork(
                        url = card.thumbnailUrl,
                        contentDescription = card.title,
                        cornerRadius = 54.dp,
                        networkMonitor = networkMonitor,
                        targetSizePx = 360,
                        modifier = Modifier.size(104.dp),
                    )
                    Text(
                        text = card.title,
                        color = palette.textPrimary,
                        fontSize = 12.5.sp,
                        fontWeight = FontWeight.SemiBold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
    }
}

private data class VibrantVibeTile(
    val label: String,
    val subtitle: String,
    val icon: ImageVector,
    val startColor: Color,
    val endColor: Color,
)

@Composable
private fun ExploreByVibeBentoGrid(
    onSelectMood: (String) -> Unit,
) {
    val palette = currentGlassPalette()
    val tiles = remember {
        listOf(
            VibrantVibeTile("Romance", "Warm & soulful", Icons.Rounded.Favorite, Color(0xFFE11D48), Color(0xFF881337)),
            VibrantVibeTile("Party", "High energy", Icons.Rounded.LocalFireDepartment, Color(0xFFF59E0B), Color(0xFFB45309)),
            VibrantVibeTile("Chill", "Easy listening", Icons.Rounded.Headphones, Color(0xFF0EA5E9), Color(0xFF0369A1)),
            VibrantVibeTile("Late Night", "After hours", Icons.Rounded.NightsStay, Color(0xFFA855F7), Color(0xFF581C87)),
            VibrantVibeTile("Commute", "Road trip", Icons.Rounded.DirectionsCar, Color(0xFF10B981), Color(0xFF047857)),
            VibrantVibeTile("Feel Good", "Bright vibes", Icons.Rounded.AutoAwesome, Color(0xFFEC4899), Color(0xFF9D174D)),
        )
    }

    Column(
        modifier = Modifier.padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = "Explore by Vibe",
            color = palette.textPrimary,
            fontSize = 20.sp,
            fontWeight = FontWeight.ExtraBold,
        )
        tiles.chunked(2).forEach { pair ->
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                pair.forEach { tile ->
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .height(78.dp)
                            .clip(RoundedCornerShape(18.dp))
                            .background(
                                Brush.linearGradient(
                                    listOf(
                                        tile.startColor.copy(alpha = if (palette.isDark) 0.58f else 0.85f),
                                        tile.endColor.copy(alpha = if (palette.isDark) 0.72f else 0.92f),
                                    ),
                                ),
                            )
                            .border(0.9.dp, Color.White.copy(alpha = 0.16f), RoundedCornerShape(18.dp))
                            .clickable { onSelectMood(tile.label) }
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                    ) {
                        Icon(
                            imageVector = tile.icon,
                            contentDescription = null,
                            tint = Color.White.copy(alpha = 0.22f),
                            modifier = Modifier
                                .size(54.dp)
                                .align(Alignment.BottomEnd),
                        )
                        Column(
                            modifier = Modifier.align(Alignment.CenterStart),
                            verticalArrangement = Arrangement.spacedBy(2.dp),
                        ) {
                            Text(
                                text = tile.label,
                                color = Color.White,
                                fontSize = 15.sp,
                                fontWeight = FontWeight.ExtraBold,
                                maxLines = 1,
                            )
                            Text(
                                text = tile.subtitle,
                                color = Color.White.copy(alpha = 0.82f),
                                fontSize = 11.5.sp,
                                fontWeight = FontWeight.Medium,
                                maxLines = 1,
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun MosaicBentoShelf(
    title: String,
    items: List<MediaCardItem>,
    networkMonitor: NetworkMonitor,
    onOpenCard: (MediaCardItem) -> Unit,
) {
    val palette = currentGlassPalette()
    if (items.size < 3) {
        CompactTwoRowMixShelf(title, items, networkMonitor, onOpenCard)
        return
    }
    val hero = items.first()
    val sideItems = items.drop(1).take(4)

    Column(
        modifier = Modifier.padding(horizontal = 16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = title,
            color = palette.textPrimary,
            fontSize = 20.sp,
            fontWeight = FontWeight.ExtraBold,
        )
        Box(
            modifier = Modifier
                .fillMaxWidth()
                .height(210.dp)
                .clip(RoundedCornerShape(20.dp))
                .background(palette.cardBg)
                .border(0.8.dp, palette.specularBorder, RoundedCornerShape(20.dp))
                .clickable { onOpenCard(hero) },
        ) {
            ResonaArtwork(
                url = hero.thumbnailUrl,
                contentDescription = hero.title,
                cornerRadius = 0.dp,
                networkMonitor = networkMonitor,
                targetSizePx = 720,
                modifier = Modifier.fillMaxSize(),
            )
            Box(
                modifier = Modifier
                    .fillMaxSize()
                    .background(
                        Brush.verticalGradient(
                            0f to Color.Transparent,
                            0.42f to Color(0x5506080E),
                            1f to Color(0xEB06080E),
                        ),
                    ),
            )
            Column(
                modifier = Modifier
                    .align(Alignment.BottomStart)
                    .padding(14.dp),
                verticalArrangement = Arrangement.spacedBy(2.dp),
            ) {
                Text(
                    text = hero.title,
                    color = Color.White,
                    fontSize = 18.sp,
                    fontWeight = FontWeight.ExtraBold,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis,
                )
                if (hero.subtitle.isNotBlank()) {
                    Text(
                        text = hero.subtitle,
                        color = Color.White.copy(alpha = 0.8f),
                        fontSize = 12.sp,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis,
                    )
                }
            }
        }
        sideItems.chunked(2).forEach { pair ->
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.spacedBy(10.dp),
            ) {
                pair.forEach { card ->
                    Row(
                        modifier = Modifier
                            .weight(1f)
                            .height(62.dp)
                            .clip(RoundedCornerShape(14.dp))
                            .background(palette.cardBg)
                            .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(14.dp))
                            .clickable { onOpenCard(card) }
                            .padding(6.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(9.dp),
                    ) {
                        ResonaArtwork(
                            url = card.thumbnailUrl,
                            contentDescription = card.title,
                            cornerRadius = 10.dp,
                            networkMonitor = networkMonitor,
                            targetSizePx = 180,
                            modifier = Modifier.size(50.dp),
                        )
                        Text(
                            text = card.title,
                            color = palette.textPrimary,
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Bold,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                            modifier = Modifier.weight(1f),
                        )
                    }
                }
                if (pair.size == 1) Spacer(modifier = Modifier.weight(1f))
            }
        }
    }
}

@Composable
private fun WidescreenShowcaseShelf(
    title: String,
    items: List<MediaCardItem>,
    networkMonitor: NetworkMonitor,
    onOpenCard: (MediaCardItem) -> Unit,
) {
    val palette = currentGlassPalette()
    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
        Text(
            text = title,
            color = palette.textPrimary,
            fontSize = 20.sp,
            fontWeight = FontWeight.ExtraBold,
            modifier = Modifier.padding(horizontal = 16.dp),
        )
        LazyRow(
            contentPadding = PaddingValues(horizontal = 16.dp),
            horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            items(items, key = { "wide_${title}_${it.id}_${it.title}" }) { card ->
                Box(
                    modifier = Modifier
                        .width(248.dp)
                        .height(142.dp)
                        .clip(RoundedCornerShape(18.dp))
                        .background(palette.cardBg)
                        .border(0.8.dp, palette.specularBorder, RoundedCornerShape(18.dp))
                        .clickable { onOpenCard(card) },
                ) {
                    ResonaArtwork(
                        url = card.thumbnailUrl,
                        contentDescription = card.title,
                        cornerRadius = 0.dp,
                        networkMonitor = networkMonitor,
                        targetSizePx = 640,
                        modifier = Modifier.fillMaxSize(),
                    )
                    Box(
                        modifier = Modifier
                            .fillMaxSize()
                            .background(
                                Brush.horizontalGradient(
                                    0f to Color(0xD806080E),
                                    0.65f to Color(0x7006080E),
                                    1f to Color.Transparent,
                                ),
                            ),
                    )
                    Box(
                        modifier = Modifier
                            .align(Alignment.BottomEnd)
                            .padding(10.dp)
                            .size(34.dp)
                            .clip(CircleShape)
                            .background(Color.White.copy(alpha = 0.22f)),
                        contentAlignment = Alignment.Center,
                    ) {
                        Icon(
                            imageVector = Icons.Rounded.PlayArrow,
                            contentDescription = "Open",
                            tint = Color.White,
                            modifier = Modifier.size(18.dp),
                        )
                    }
                    Column(
                        modifier = Modifier
                            .align(Alignment.BottomStart)
                            .padding(start = 12.dp, bottom = 12.dp, end = 52.dp),
                        verticalArrangement = Arrangement.spacedBy(2.dp),
                    ) {
                        Text(
                            text = card.title,
                            color = Color.White,
                            fontSize = 14.5.sp,
                            fontWeight = FontWeight.ExtraBold,
                            maxLines = 2,
                            overflow = TextOverflow.Ellipsis,
                        )
                        if (card.subtitle.isNotBlank()) {
                            Text(
                                text = card.subtitle,
                                color = Color.White.copy(alpha = 0.78f),
                                fontSize = 11.5.sp,
                                maxLines = 1,
                                overflow = TextOverflow.Ellipsis,
                            )
                        }
                    }
                }
            }
        }
    }
}
