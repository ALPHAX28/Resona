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
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.rounded.AutoAwesome
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Bolt
import androidx.compose.material.icons.rounded.Celebration
import androidx.compose.material.icons.rounded.Close
import androidx.compose.material.icons.rounded.CloudQueue
import androidx.compose.material.icons.rounded.Coffee
import androidx.compose.material.icons.rounded.DirectionsCar
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.FitnessCenter
import androidx.compose.material.icons.rounded.MusicNote
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.Psychology
import androidx.compose.material.icons.rounded.Search
import androidx.compose.material.icons.rounded.Shuffle
import androidx.compose.material.icons.rounded.SportsEsports
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.rotate
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.ArtistRef
import com.resona.music.model.CatalogShelf
import com.resona.music.model.DiscoverTab
import com.resona.music.model.ExploreData
import com.resona.music.model.MediaCardItem
import com.resona.music.model.MoodItem
import com.resona.music.model.TrackItem
import com.resona.music.ui.components.FrostedPillButton
import com.resona.music.ui.components.MediaGridCard
import com.resona.music.ui.components.PageBackPill
import com.resona.music.ui.components.ResonaArtwork
import com.resona.music.ui.components.SegmentedGlassTabs
import com.resona.music.ui.components.ShimmerBox
import com.resona.music.ui.components.TrackRowItem
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette

/**
 * Pure Mobile Discover Experience:
 * - Non-scrolling segmented bar (All · Charts · Moods · Genres)
 * - Ranked Top Charts & Widescreen 16:9 Music Videos
 * - Colorful Spotify-inspired Moods & Genres Visual Tiles with tilted icon watermarks
 */
@Composable
fun ExploreScreen(
    explore: ExploreData?,
    selectedTab: DiscoverTab,
    filterText: String,
    isLoading: Boolean,
    isCompactWidth: Boolean,
    activeVideoId: String?,
    isBuffering: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onSelectTab: (DiscoverTab) -> Unit,
    onFilterChange: (String) -> Unit,
    onOpenMood: (MoodItem) -> Unit,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onTrackMore: (TrackItem) -> Unit,
    onOpenCard: (MediaCardItem) -> Unit,
) {
    val palette = currentGlassPalette()
    val cols = if (isCompactWidth) 2 else 4
    val cleanQuery = filterText.trim()

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(top = 6.dp, bottom = bottomPadding + 18.dp),
        verticalArrangement = Arrangement.spacedBy(20.dp),
    ) {
        item(key = "disc-header") {
            Column(
                modifier = Modifier.padding(horizontal = 16.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                Text(
                    text = "Explore Music",
                    color = palette.textPrimary,
                    fontSize = 26.sp,
                    fontWeight = FontWeight.ExtraBold,
                )

                SegmentedGlassTabs(
                    labels = DiscoverTab.entries.map { it.label },
                    selectedIndex = selectedTab.ordinal,
                    onSelect = { ix -> onSelectTab(DiscoverTab.entries[ix]) },
                    scrollable = false,
                )

                // Show inline filter primarily when browsing Moods/Genres/All
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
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
                        if (filterText.isEmpty()) {
                            Text("Filter charts, moods & genres...", color = palette.textMuted, fontSize = 13.5.sp)
                        }
                        BasicTextField(
                            value = filterText,
                            onValueChange = onFilterChange,
                            singleLine = true,
                            textStyle = TextStyle(color = palette.textPrimary, fontSize = 13.5.sp),
                            cursorBrush = SolidColor(ResonaWaveMint),
                            modifier = Modifier.fillMaxWidth(),
                        )
                    }
                    if (filterText.isNotEmpty()) {
                        IconButton(onClick = { onFilterChange("") }, modifier = Modifier.size(28.dp)) {
                            Icon(Icons.Rounded.Close, contentDescription = "Clear", tint = palette.textMuted, modifier = Modifier.size(16.dp))
                        }
                    }
                }
            }
        }

        if (explore == null && isLoading) {
            item(key = "disc-skeleton") {
                Column(
                    modifier = Modifier.padding(horizontal = 16.dp),
                    verticalArrangement = Arrangement.spacedBy(12.dp),
                ) {
                    repeat(4) {
                        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                            ShimmerBox(modifier = Modifier.weight(1f).height(76.dp), shape = RoundedCornerShape(16.dp))
                            ShimmerBox(modifier = Modifier.weight(1f).height(76.dp), shape = RoundedCornerShape(16.dp))
                        }
                    }
                }
            }
        }

        if (explore != null) {
            val showCharts = selectedTab == DiscoverTab.ALL || selectedTab == DiscoverTab.CHARTS

            if (showCharts && (explore.trending.isNotEmpty() || explore.chartSongs.isNotEmpty())) {
                val tracks = (explore.trending.ifEmpty { explore.chartSongs }).let { list ->
                    if (cleanQuery.isEmpty()) list
                    else list.filter { it.title.contains(cleanQuery, true) || it.artistLine().contains(cleanQuery, true) }
                }
                if (tracks.isNotEmpty()) {
                    item(key = "disc-charts-hdr") {
                        Text(
                            text = "Top Charts · ${explore.country}",
                            color = palette.textPrimary,
                            fontSize = 20.sp,
                            fontWeight = FontWeight.ExtraBold,
                            modifier = Modifier.padding(horizontal = 16.dp),
                        )
                    }
                    val ranked = if (selectedTab == DiscoverTab.CHARTS) tracks else tracks.take(8)
                    items(ranked.withIndex().toList(), key = { (_, t) -> "dc_${t.videoId}" }) { (idx, track) ->
                        Box(modifier = Modifier.padding(horizontal = 8.dp)) {
                            TrackRowItem(
                                track = track,
                                isActive = track.videoId == activeVideoId,
                                isBuffering = isBuffering,
                                networkMonitor = networkMonitor,
                                indexNumber = idx + 1,
                                onPlay = { onPlayTrack(track, tracks) },
                                onAddQueue = { onEnqueueTrack(track) },
                                onMore = { onTrackMore(track) },
                            )
                        }
                    }
                }
            }

            if (showCharts && explore.chartArtists.isNotEmpty() && cleanQuery.isEmpty()) {
                item(key = "disc-artists") {
                    Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                        Text(
                            text = "Top Artists",
                            color = palette.textPrimary,
                            fontSize = 20.sp,
                            fontWeight = FontWeight.ExtraBold,
                            modifier = Modifier.padding(horizontal = 16.dp),
                        )
                        LazyRow(
                            contentPadding = PaddingValues(horizontal = 16.dp),
                            horizontalArrangement = Arrangement.spacedBy(14.dp),
                        ) {
                            items(explore.chartArtists, key = { "da_${it.id}" }) { art ->
                                MediaGridCard(
                                    card = art,
                                    networkMonitor = networkMonitor,
                                    onClick = { onOpenCard(art) },
                                    modifier = Modifier.width(126.dp),
                                )
                            }
                        }
                    }
                }
            }

            val visibleGroups = explore.moodGroups.filter { grp ->
                val isMood = grp.title.contains("Mood", ignoreCase = true)
                when (selectedTab) {
                    DiscoverTab.ALL -> true
                    DiscoverTab.CHARTS -> false
                    DiscoverTab.MOODS -> isMood
                    DiscoverTab.GENRES -> !isMood
                }
            }.mapNotNull { grp ->
                val matching = if (cleanQuery.isEmpty()) grp.items
                else grp.items.filter { it.title.contains(cleanQuery, ignoreCase = true) }
                if (matching.isEmpty()) null else grp.copy(items = matching)
            }

            visibleGroups.forEachIndexed { gIdx, grp ->
                item(key = "grp-title-$gIdx-${grp.title}") {
                    Row(
                        modifier = Modifier.padding(horizontal = 16.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        Text(
                            text = grp.title,
                            color = palette.textPrimary,
                            fontSize = 20.sp,
                            fontWeight = FontWeight.ExtraBold,
                        )
                        Box(
                            modifier = Modifier
                                .clip(CircleShape)
                                .background(palette.pillBg)
                                .padding(horizontal = 8.dp, vertical = 2.dp),
                        ) {
                            Text("${grp.items.size}", color = palette.textMuted, fontSize = 11.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }

                val rows = grp.items.chunked(cols)
                items(rows.indices.toList(), key = { r -> "grp-${gIdx}-row-$r" }) { r ->
                    Row(
                        modifier = Modifier
                            .fillMaxWidth()
                            .padding(horizontal = 16.dp),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        rows[r].forEach { mood ->
                            MoodVisualTile(
                                mood = mood,
                                onClick = { onOpenMood(mood) },
                                modifier = Modifier.weight(1f),
                            )
                        }
                        repeat(cols - rows[r].size) { Spacer(modifier = Modifier.weight(1f)) }
                    }
                }
            }
        }
    }
}

@Composable
fun MoodVisualTile(
    mood: MoodItem,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    val (icon, defaultColor, defaultSub) = moodIconAndColor(mood.title)
    val accent = if (mood.colorHex != 0xFF16E69DL) Color(mood.colorHex) else defaultColor

    Box(
        modifier = modifier
            .height(78.dp)
            .clip(RoundedCornerShape(16.dp))
            .background(
                Brush.horizontalGradient(
                    listOf(
                        accent.copy(alpha = if (palette.isDark) 0.24f else 0.18f),
                        palette.cardBg,
                    ),
                ),
            )
            .border(0.8.dp, accent.copy(alpha = 0.30f), RoundedCornerShape(16.dp))
            .clickable(onClick = onClick),
    ) {
        // Left vibrant accent stripe
        Box(
            modifier = Modifier
                .align(Alignment.CenterStart)
                .width(4.dp)
                .height(42.dp)
                .clip(RoundedCornerShape(topEnd = 4.dp, bottomEnd = 4.dp))
                .background(accent),
        )

        // Subtle tilted watermark: typographic language glyph / monogram for languages & genres, icon for moods
        val glyph = genreScriptGlyph(mood.title)
        if (glyph != null) {
            Text(
                text = glyph,
                color = accent.copy(alpha = 0.28f),
                fontSize = if (glyph.length == 1) 42.sp else 30.sp,
                fontWeight = FontWeight.Black,
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .padding(end = 8.dp, bottom = 2.dp)
                    .rotate(-10f),
            )
        } else {
            Icon(
                imageVector = icon,
                contentDescription = null,
                tint = accent.copy(alpha = 0.24f),
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .offset(x = 6.dp, y = 6.dp)
                    .size(50.dp)
                    .rotate(-14f),
            )
        }

        Column(
            modifier = Modifier
                .align(Alignment.CenterStart)
                .padding(start = 14.dp, end = 34.dp),
            verticalArrangement = Arrangement.spacedBy(2.dp),
        ) {
            Text(
                text = mood.title,
                color = palette.textPrimary,
                fontSize = 14.5.sp,
                fontWeight = FontWeight.Bold,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
            Text(
                text = mood.subtitle.ifBlank { defaultSub },
                color = palette.textMuted,
                fontSize = 11.sp,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis,
            )
        }
    }
}

fun moodIconAndColor(title: String): Triple<ImageVector, Color, String> {
    val low = title.lowercase()
    return when {
        "chill" in low -> Triple(Icons.Rounded.Coffee, Color(0xFF38BDF8), "Easy listening")
        "commute" in low -> Triple(Icons.Rounded.DirectionsCar, Color(0xFF60A5FA), "Roadtrip mix")
        "energize" in low -> Triple(Icons.Rounded.Bolt, Color(0xFFFBBF24), "High-tempo boost")
        "feel" in low -> Triple(Icons.Rounded.AutoAwesome, Color(0xFFFB7185), "Bright uplifting")
        "focus" in low -> Triple(Icons.Rounded.Psychology, Color(0xFF818CF8), "Deep work flow")
        "gaming" in low -> Triple(Icons.Rounded.SportsEsports, Color(0xFFA78BFA), "Synth & bass")
        "party" in low -> Triple(Icons.Rounded.Celebration, Color(0xFFF472B6), "Late night mix")
        "romance" in low -> Triple(Icons.Rounded.FavoriteBorder, Color(0xFFF43F5E), "Slow & soulful")
        "sad" in low -> Triple(Icons.Rounded.CloudQueue, Color(0xFF94A3B8), "Introspective")
        "sleep" in low -> Triple(Icons.Rounded.Bedtime, Color(0xFF8B5CF6), "Calm ambient")
        "workout" in low -> Triple(Icons.Rounded.FitnessCenter, Color(0xFFF97316), "Cardio & lift")
        else -> Triple(Icons.Rounded.MusicNote, Color(0xFF2DD4BF), "Curated mix")
    }
}

private fun genreScriptGlyph(title: String): String? {
    val low = title.lowercase()
    return when {
        "bengali" in low -> "ব"
        "hindi" in low -> "अ"
        "tamil" in low -> "அ"
        "telugu" in low -> "అ"
        "punjabi" in low -> "ਪ"
        "malayalam" in low -> "അ"
        "kannada" in low -> "ಅ"
        "gujarati" in low -> "અ"
        "marathi" in low -> "म"
        "bhojpuri" in low -> "भ"
        "odia" in low || "oriya" in low -> "ଅ"
        "assamese" in low -> "অ"
        "urdu" in low || "ghazal" in low -> "ع"
        "arabic" in low -> "ع"
        "persian" in low -> "ف"
        "korean" in low || "k-pop" in low -> "가"
        "japanese" in low || "j-pop" in low -> "あ"
        "mandarin" in low || "chinese" in low || "c-pop" in low -> "音"
        "russian" in low -> "Я"
        "greek" in low -> "Ω"
        "bollywood" in low -> "ब"
        "haryanvi" in low -> "ह"
        "rajasthani" in low -> "र"
        "carnatic" in low || "hindustani" in low || "classical" in low -> "ॐ"
        "indian pop" in low -> "IN"
        "african" in low -> "AF"
        "country" in low -> "CW"
        "dance" in low || "electronic" in low || "edm" in low -> "ED"
        "decades" in low -> "90"
        "desi" in low || "hip-hop" in low || "hip hop" in low -> "HH"
        "devotional" in low -> "ॐ"
        "family" in low -> "FM"
        "folk" in low -> "FK"
        "indie" in low -> "ID"
        "jazz" in low -> "JZ"
        "latin" in low -> "LT"
        "metal" in low -> "MT"
        "pop" in low -> "PP"
        "r&b" in low || "soul" in low -> "RB"
        "reggae" in low -> "RG"
        "rock" in low -> "RK"
        "sufi" in low -> "ع"
        // Only moods use the icon branch; everything else gets its 2-letter monogram
        listOf("chill", "commute", "energize", "feel good", "focus", "gaming", "party", "romance", "sad", "sleep", "workout")
            .any { it in low } -> null
        else -> title.trim().split(Regex("[\\s&-]+")).filter { it.isNotEmpty() }
            .take(2).joinToString("") { it.take(1).uppercase() }.ifBlank { "♪" }
    }
}

@Composable
fun MoodPlaylistsScreen(
    title: String,
    shelves: List<CatalogShelf>,
    isLoading: Boolean,
    isCompactWidth: Boolean,
    networkMonitor: NetworkMonitor,
    bottomPadding: Dp,
    onBack: () -> Unit,
    onOpenCard: (MediaCardItem) -> Unit,
    activeVideoId: String? = null,
    isBuffering: Boolean = false,
    onPlayTrack: (TrackItem, List<TrackItem>?) -> Unit = { _, _ -> },
    onEnqueueTrack: (TrackItem) -> Unit = {},
    onTrackMore: (TrackItem) -> Unit = {},
) {
    val palette = currentGlassPalette()
    val cols = if (isCompactWidth) 2 else 4
    val (_, accent, defaultSub) = moodIconAndColor(title)
    val trackShelves = shelves.filter { it.tracks.isNotEmpty() }
    val cardShelves = shelves.filter { it.items.isNotEmpty() }
    val heroTracks = trackShelves.firstOrNull()?.tracks.orEmpty()

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(bottom = bottomPadding + 18.dp),
        verticalArrangement = Arrangement.spacedBy(18.dp),
    ) {
        item(key = "mood-hero") {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .background(
                        Brush.verticalGradient(
                            listOf(accent.copy(alpha = if (palette.isDark) 0.30f else 0.18f), Color.Transparent),
                        ),
                    )
                    .padding(horizontal = 16.dp, vertical = 12.dp),
                verticalArrangement = Arrangement.spacedBy(12.dp),
            ) {
                PageBackPill(onBack = onBack)
                Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
                    Text(
                        text = title,
                        color = palette.textPrimary,
                        fontSize = 30.sp,
                        fontWeight = FontWeight.ExtraBold,
                    )
                    Text(
                        text = defaultSub,
                        color = palette.textMuted,
                        fontSize = 13.5.sp,
                    )
                }
                if (heroTracks.isNotEmpty()) {
                    Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                        FrostedPillButton(
                            text = "Play All",
                            leadingIcon = Icons.Rounded.PlayArrow,
                            primary = true,
                            onClick = { onPlayTrack(heroTracks.first(), heroTracks) },
                        )
                        FrostedPillButton(
                            text = "Shuffle",
                            leadingIcon = Icons.Rounded.Shuffle,
                            onClick = {
                                val sh = heroTracks.shuffled()
                                onPlayTrack(sh.first(), sh)
                            },
                        )
                    }
                }
            }
        }
        if (isLoading && shelves.isEmpty()) {
            item {
                Column(modifier = Modifier.padding(horizontal = 16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    repeat(4) { ShimmerBox(modifier = Modifier.fillMaxWidth().height(60.dp)) }
                    Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        ShimmerBox(modifier = Modifier.weight(1f).height(175.dp))
                        ShimmerBox(modifier = Modifier.weight(1f).height(175.dp))
                    }
                }
            }
        } else {
            trackShelves.forEachIndexed { sIdx, shelf ->
                item(key = "mood-tr-hdr-$sIdx") {
                    Text(
                        text = shelf.title.ifBlank { "Top Tracks" },
                        color = palette.textPrimary,
                        fontSize = 19.sp,
                        fontWeight = FontWeight.ExtraBold,
                        modifier = Modifier.padding(horizontal = 16.dp),
                    )
                }
                items(shelf.tracks.take(20), key = { "mt_${sIdx}_${it.videoId}" }) { track ->
                    Box(modifier = Modifier.padding(horizontal = 8.dp)) {
                        TrackRowItem(
                            track = track,
                            isActive = track.videoId == activeVideoId,
                            isBuffering = isBuffering,
                            networkMonitor = networkMonitor,
                            onPlay = { onPlayTrack(track, shelf.tracks) },
                            onAddQueue = { onEnqueueTrack(track) },
                            onMore = { onTrackMore(track) },
                        )
                    }
                }
            }
            cardShelves.forEachIndexed { sIdx, shelf ->
                item(key = "mood-card-hdr-$sIdx") {
                    Text(
                        text = shelf.title.ifBlank { "Collections" },
                        color = palette.textPrimary,
                        fontSize = 19.sp,
                        fontWeight = FontWeight.ExtraBold,
                        modifier = Modifier.padding(horizontal = 16.dp),
                    )
                }
                items(shelf.items.chunked(cols)) { row ->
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
    }
}
