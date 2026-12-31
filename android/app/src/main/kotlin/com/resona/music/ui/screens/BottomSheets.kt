package com.resona.music.ui.screens

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.gestures.detectHorizontalDragGestures
import androidx.compose.foundation.gestures.detectTapGestures
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.PlaylistAdd
import androidx.compose.material.icons.automirrored.rounded.QueueMusic
import androidx.compose.material.icons.rounded.Add
import androidx.compose.material.icons.rounded.Album
import androidx.compose.material.icons.rounded.Bedtime
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.DownloadDone
import androidx.compose.material.icons.rounded.Favorite
import androidx.compose.material.icons.rounded.FavoriteBorder
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.Info
import androidx.compose.material.icons.rounded.Person
import androidx.compose.material.icons.rounded.PlayArrow
import androidx.compose.material.icons.rounded.TimerOff
import androidx.compose.material.icons.rounded.Tune
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberModalBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.data.NetworkMonitor
import com.resona.music.model.ArtistDetailData
import com.resona.music.model.ArtistRef
import com.resona.music.model.LocalPlaylist
import com.resona.music.model.PlaybackUiState
import com.resona.music.model.TrackItem
import com.resona.music.model.formatDurationMs
import com.resona.music.player.ResonaAudioDsp
import com.resona.music.ui.components.FrostedPillButton
import com.resona.music.ui.components.GlassCard
import com.resona.music.ui.components.ResonaArtwork
import com.resona.music.ui.components.horizontalEdgeFade
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette
import com.resona.music.viewmodel.ActiveBottomSheet
import kotlin.math.roundToInt

@OptIn(ExperimentalMaterial3Api::class, ExperimentalLayoutApi::class)
@Composable
fun ResonaModalHost(
    sheet: ActiveBottomSheet?,
    localPlaylists: List<LocalPlaylist>,
    isLiked: (String) -> Boolean,
    playback: PlaybackUiState,
    nowPlayingArtistInfo: ArtistDetailData? = null,
    networkMonitor: NetworkMonitor,
    onDismiss: () -> Unit,
    onSwitchSheet: (ActiveBottomSheet) -> Unit,
    onPlayTrack: (TrackItem) -> Unit,
    onEnqueueTrack: (TrackItem) -> Unit,
    onToggleLike: (TrackItem) -> Unit,
    onOpenArtist: (String) -> Unit,
    onOpenArtistRef: (ArtistRef) -> Unit = { ref -> ref.id?.let(onOpenArtist) },
    onOpenAlbum: (String) -> Unit,
    onAddToPlaylist: (LocalPlaylist, TrackItem) -> Unit,
    onCreatePlaylist: (String, String?, TrackItem?) -> Unit,
    onSetSleepTimer: (Int?) -> Unit,
    downloadedIds: Set<String> = emptySet(),
    downloadingIds: Set<String> = emptySet(),
    onToggleDownload: (TrackItem) -> Unit = {},
    onFetchArtistPreview: suspend (ArtistRef) -> ArtistDetailData? = { null },
) {
    val palette = currentGlassPalette()
    if (sheet == null) return

    if (sheet is ActiveBottomSheet.CreatePlaylist) {
        var title by remember { mutableStateOf("") }
        var desc by remember { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = onDismiss,
            containerColor = palette.sheetBg,
            title = { Text("Create Playlist", color = palette.textPrimary, fontWeight = FontWeight.Bold) },
            text = {
                Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    OutlinedTextField(value = title, onValueChange = { title = it }, label = { Text("Playlist name") }, singleLine = true)
                    OutlinedTextField(value = desc, onValueChange = { desc = it }, label = { Text("Description (optional)") }, maxLines = 2)
                }
            },
            confirmButton = {
                TextButton(onClick = {
                    onCreatePlaylist(title, desc.takeIf { it.isNotBlank() }, sheet.initialTrack)
                    onDismiss()
                }) { Text("Create", color = ResonaWaveMint, fontWeight = FontWeight.Bold) }
            },
            dismissButton = {
                TextButton(onClick = onDismiss) { Text("Cancel", color = palette.textMuted) }
            },
        )
        return
    }

    val sheetState = rememberModalBottomSheetState(skipPartiallyExpanded = true)
    ModalBottomSheet(
        onDismissRequest = onDismiss,
        sheetState = sheetState,
        containerColor = palette.sheetBg,
    ) {
        Column(
            modifier = Modifier
                .fillMaxWidth()
                .navigationBarsPadding()
                .padding(horizontal = 18.dp, vertical = 8.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            when (sheet) {
                is ActiveBottomSheet.TrackActions -> {
                    val t = sheet.track
                    SheetTrackHeader(t, networkMonitor)
                    HorizontalDivider(color = palette.subtleBorder)
                    SheetActionRow("Play Now", Icons.Rounded.PlayArrow) {
                        onPlayTrack(t)
                        onDismiss()
                    }
                    SheetActionRow("Add to Queue", Icons.AutoMirrored.Rounded.QueueMusic) {
                        onEnqueueTrack(t)
                        onDismiss()
                    }
                    SheetActionRow(
                        if (isLiked(t.videoId)) "Remove from Liked Songs" else "Add to Liked Songs",
                        if (isLiked(t.videoId)) Icons.Rounded.Favorite else Icons.Rounded.FavoriteBorder,
                    ) {
                        onToggleLike(t)
                        onDismiss()
                    }
                    SheetActionRow("Add to Playlist", Icons.AutoMirrored.Rounded.PlaylistAdd) {
                        onSwitchSheet(ActiveBottomSheet.AddToPlaylist(t))
                    }
                    val isDl = t.videoId in downloadedIds
                    val isDlBusy = t.videoId in downloadingIds
                    SheetActionRow(
                        label = when {
                            isDlBusy -> "Downloading..."
                            isDl -> "Remove Download"
                            else -> "Download"
                        },
                        icon = if (isDl) Icons.Rounded.DownloadDone else Icons.Rounded.Download,
                    ) {
                        if (!isDlBusy) {
                            onToggleDownload(t)
                            onDismiss()
                        }
                    }
                    val distinctArtists = t.artists.filter { it.name.isNotBlank() }.distinctBy { it.name.lowercase() }
                    distinctArtists.take(4).forEach { art ->
                        SheetActionRow("Go to ${art.name}", Icons.Rounded.Person) {
                            onDismiss()
                            onOpenArtistRef(art)
                        }
                    }
                    t.album?.id?.let { albId ->
                        SheetActionRow("View Album", Icons.Rounded.Album) {
                            onDismiss()
                            onOpenAlbum(albId)
                        }
                    }
                    SheetActionRow("Details", Icons.Rounded.Info) {
                        onSwitchSheet(ActiveBottomSheet.SongInfo(t))
                    }
                }

                is ActiveBottomSheet.AddToPlaylist -> {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text("Add to Playlist", color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.Bold)
                        FrostedPillButton("New", leadingIcon = Icons.Rounded.Add, primary = true) {
                            onSwitchSheet(ActiveBottomSheet.CreatePlaylist(sheet.track))
                        }
                    }
                    if (localPlaylists.isEmpty()) {
                        Text("No playlists created yet. Tap New above to create one.", color = palette.textMuted, fontSize = 13.sp)
                    } else {
                        localPlaylists.forEach { pl ->
                            GlassCard(shape = RoundedCornerShape(14.dp), onClick = {
                                onAddToPlaylist(pl, sheet.track)
                                onDismiss()
                            }) {
                                Row(
                                    modifier = Modifier.fillMaxWidth().padding(12.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.SpaceBetween,
                                ) {
                                    Text(pl.title, color = palette.textPrimary, fontSize = 14.5.sp, fontWeight = FontWeight.SemiBold)
                                    Text("${pl.tracks.size} songs", color = palette.textMuted, fontSize = 12.sp)
                                }
                            }
                        }
                    }
                }

                is ActiveBottomSheet.SongInfo -> {
                    val t = sheet.track
                    val artists = remember(t.videoId, t.artists) {
                        t.artists.filter { it.name.isNotBlank() }.distinctBy { it.name.lowercase() }
                    }
                    var selectedArtist by remember(t.videoId) { mutableStateOf(artists.firstOrNull()) }
                    var previewArtistInfo by remember(t.videoId) {
                        mutableStateOf(
                            nowPlayingArtistInfo?.takeIf { info ->
                                val first = artists.firstOrNull()
                                first != null && (
                                    (!first.id.isNullOrBlank() && first.id == info.channelId) ||
                                        (first.id.isNullOrBlank() && first.name.equals(info.name, ignoreCase = true))
                                    )
                            },
                        )
                    }
                    var previewLoading by remember(t.videoId) { mutableStateOf(false) }

                    androidx.compose.runtime.LaunchedEffect(
                        selectedArtist?.id,
                        selectedArtist?.name,
                        nowPlayingArtistInfo?.channelId,
                        nowPlayingArtistInfo?.description,
                    ) {
                        val art = selectedArtist ?: return@LaunchedEffect
                        val matchesActive = nowPlayingArtistInfo?.takeIf { info ->
                            (!art.id.isNullOrBlank() && art.id == info.channelId) ||
                                (art.id.isNullOrBlank() && art.name.equals(info.name, ignoreCase = true))
                        }
                        if (matchesActive != null) {
                            previewArtistInfo = matchesActive
                            previewLoading = false
                            return@LaunchedEffect
                        }
                        val alreadyMatches = previewArtistInfo?.let { cur ->
                            (!art.id.isNullOrBlank() && art.id == cur.channelId) ||
                                (art.id.isNullOrBlank() && art.name.equals(cur.name, ignoreCase = true))
                        } == true
                        if (alreadyMatches) {
                            previewLoading = false
                            return@LaunchedEffect
                        }
                        previewArtistInfo = null
                        previewLoading = true
                        val fetched = onFetchArtistPreview(art)
                        val stillSelected = selectedArtist?.id == art.id &&
                            selectedArtist?.name.equals(art.name, ignoreCase = true)
                        if (stillSelected) {
                            previewArtistInfo = fetched
                            previewLoading = false
                        }
                    }

                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .verticalScroll(rememberScrollState()),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        SheetTrackHeader(t, networkMonitor)
                        HorizontalDivider(color = palette.subtleBorder)

                        Text("Song Details", color = palette.textPrimary, fontSize = 15.5.sp, fontWeight = FontWeight.ExtraBold)
                        InfoKeyValue("Title", t.title)
                        InfoKeyValue("Artists", t.artistLine())
                        t.album?.name?.takeIf { it.isNotBlank() }?.let { InfoKeyValue("Album", it) }
                        t.duration?.takeIf { it.isNotBlank() }?.let { InfoKeyValue("Duration", it) }

                        Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            FrostedPillButton("Add to Playlist", leadingIcon = Icons.AutoMirrored.Rounded.PlaylistAdd, compact = true) {
                                onSwitchSheet(ActiveBottomSheet.AddToPlaylist(t))
                            }
                            t.album?.id?.let { albId ->
                                FrostedPillButton("View Album", leadingIcon = Icons.Rounded.Album, compact = true) {
                                    onDismiss()
                                    onOpenAlbum(albId)
                                }
                            }
                        }

                        if (artists.isNotEmpty()) {
                            HorizontalDivider(color = palette.subtleBorder)
                            Text("Artists", color = palette.textPrimary, fontSize = 15.5.sp, fontWeight = FontWeight.ExtraBold)
                            FlowRow(
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                                verticalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                artists.forEach { art ->
                                    val isSel = art == selectedArtist
                                    FrostedPillButton(
                                        text = art.name,
                                        leadingIcon = Icons.Rounded.Person,
                                        primary = isSel,
                                        compact = true,
                                    ) {
                                        selectedArtist = art
                                    }
                                }
                            }
                        }

                        val activeArtist = selectedArtist
                        if (activeArtist != null) {
                            HorizontalDivider(color = palette.subtleBorder)
                            Text("About Artist", color = palette.textPrimary, fontSize = 15.5.sp, fontWeight = FontWeight.ExtraBold)
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                ResonaArtwork(
                                    url = previewArtistInfo?.thumbnailUrl,
                                    contentDescription = previewArtistInfo?.name ?: activeArtist.name,
                                    circle = true,
                                    networkMonitor = networkMonitor,
                                    modifier = Modifier.size(50.dp),
                                )
                                Column(modifier = Modifier.weight(1f)) {
                                    Text(
                                        previewArtistInfo?.name ?: activeArtist.name,
                                        color = palette.textPrimary,
                                        fontSize = 15.5.sp,
                                        fontWeight = FontWeight.Bold,
                                    )
                                }
                                FrostedPillButton("Profile", primary = true, compact = true) {
                                    onDismiss()
                                    val targetId = previewArtistInfo?.channelId ?: activeArtist.id
                                    if (!targetId.isNullOrBlank()) {
                                        onOpenArtist(targetId)
                                    } else {
                                        onOpenArtistRef(activeArtist)
                                    }
                                }
                            }
                            if (previewLoading && previewArtistInfo == null) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                                ) {
                                    CircularProgressIndicator(
                                        modifier = Modifier.size(14.dp),
                                        strokeWidth = 2.dp,
                                        color = ResonaWaveMint,
                                    )
                                    Text("Loading artist bio...", color = palette.textMuted, fontSize = 12.5.sp)
                                }
                            } else {
                                val bio = previewArtistInfo?.description?.trim().orEmpty()
                                if (bio.isNotEmpty()) {
                                    Text(
                                        text = bio,
                                        color = palette.textMuted,
                                        fontSize = 13.sp,
                                        lineHeight = 19.sp,
                                    )
                                } else {
                                    Text(
                                        text = "No bio available for this artist.",
                                        color = palette.textMuted.copy(alpha = 0.78f),
                                        fontSize = 12.5.sp,
                                    )
                                }
                            }
                        }
                    }
                }

                is ActiveBottomSheet.SleepTimer -> {
                    val presets = listOf(10, 15, 30, 45, 60, 90)
                    var selectedMinutes by remember { mutableIntStateOf(30) }
                    val remaining = playback.sleepTimerRemainingMs

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.SpaceBetween,
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(12.dp),
                        ) {
                            Box(
                                modifier = Modifier
                                    .size(42.dp)
                                    .clip(CircleShape)
                                    .background(ResonaWaveMint.copy(alpha = 0.16f))
                                    .border(0.8.dp, ResonaWaveMint.copy(alpha = 0.45f), CircleShape),
                                contentAlignment = Alignment.Center,
                            ) {
                                Icon(
                                    imageVector = Icons.Rounded.Bedtime,
                                    contentDescription = null,
                                    tint = ResonaWaveMint,
                                    modifier = Modifier.size(21.dp),
                                )
                            }
                            Column {
                                Text("Sleep Timer", color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.ExtraBold)
                                Text(
                                    text = if (remaining != null) "Music will fade & pause soon" else "Auto-pause playback after a set duration",
                                    color = palette.textMuted,
                                    fontSize = 12.sp,
                                )
                            }
                        }
                        if (remaining != null) {
                            Box(
                                modifier = Modifier
                                    .clip(CircleShape)
                                    .background(ResonaWaveMint.copy(alpha = 0.18f))
                                    .border(0.8.dp, ResonaWaveMint.copy(alpha = 0.5f), CircleShape)
                                    .padding(horizontal = 11.dp, vertical = 5.dp),
                            ) {
                                Text(
                                    text = "${formatDurationMs(remaining)} left",
                                    color = ResonaWaveMint,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Bold,
                                )
                            }
                        }
                    }

                    HorizontalDivider(color = palette.subtleBorder)

                    // 2x3 sleek frosted preset tiles
                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        presets.chunked(3).forEach { rowPresets ->
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.spacedBy(8.dp),
                            ) {
                                rowPresets.forEach { mins ->
                                    val isChosen = selectedMinutes == mins
                                    Box(
                                        modifier = Modifier
                                            .weight(1f)
                                            .height(48.dp)
                                            .clip(RoundedCornerShape(14.dp))
                                            .background(if (isChosen) ResonaWaveMint.copy(alpha = 0.18f) else palette.cardBg)
                                            .border(
                                                width = if (isChosen) 1.dp else 0.8.dp,
                                                color = if (isChosen) ResonaWaveMint.copy(alpha = 0.7f) else palette.subtleBorder,
                                                shape = RoundedCornerShape(14.dp),
                                            )
                                            .clickable {
                                                selectedMinutes = mins
                                                onSetSleepTimer(mins)
                                                onDismiss()
                                            },
                                        contentAlignment = Alignment.Center,
                                    ) {
                                        Text(
                                            text = "$mins min",
                                            color = if (isChosen) ResonaWaveMint else palette.textPrimary,
                                            fontSize = 14.sp,
                                            fontWeight = FontWeight.Bold,
                                        )
                                    }
                                }
                            }
                        }
                    }

                    // Custom Duration Slider Card
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .clip(RoundedCornerShape(16.dp))
                            .background(palette.cardBg)
                            .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(16.dp))
                            .padding(horizontal = 14.dp, vertical = 12.dp),
                        verticalArrangement = Arrangement.spacedBy(6.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            Text("Custom Duration", color = palette.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold)
                            Text("$selectedMinutes min", color = ResonaWaveMint, fontSize = 13.5.sp, fontWeight = FontWeight.Bold)
                        }
                        ResonaSheetSlider(
                            value = selectedMinutes.toFloat(),
                            onValueChange = { selectedMinutes = it.roundToInt().coerceIn(5, 120) },
                            valueRange = 5f..120f,
                            accentColor = ResonaWaveMint,
                        )
                    }

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.spacedBy(10.dp),
                    ) {
                        if (remaining != null) {
                            Box(
                                modifier = Modifier
                                    .weight(1f)
                                    .height(44.dp)
                                    .clip(CircleShape)
                                    .background(Color(0xFFEF4444).copy(alpha = 0.14f))
                                    .border(0.8.dp, Color(0xFFEF4444).copy(alpha = 0.4f), CircleShape)
                                    .clickable {
                                        onSetSleepTimer(null)
                                        onDismiss()
                                    },
                                contentAlignment = Alignment.Center,
                            ) {
                                Row(
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(6.dp),
                                ) {
                                    Icon(Icons.Rounded.TimerOff, contentDescription = null, tint = Color(0xFFF87171), modifier = Modifier.size(17.dp))
                                    Text("Turn Off", color = Color(0xFFF87171), fontSize = 13.5.sp, fontWeight = FontWeight.Bold)
                                }
                            }
                        }
                        Box(
                            modifier = Modifier
                                .weight(1f)
                                .height(44.dp)
                                .clip(CircleShape)
                                .background(palette.ctaBg)
                                .clickable {
                                    onSetSleepTimer(selectedMinutes)
                                    onDismiss()
                                },
                            contentAlignment = Alignment.Center,
                        ) {
                            Text("Start ${selectedMinutes}m Timer", color = palette.ctaFg, fontSize = 14.sp, fontWeight = FontWeight.Bold)
                        }
                    }
                }

                is ActiveBottomSheet.Equalizer -> {
                    val eqState by ResonaAudioDsp.state.collectAsState()
                    val bandLabels = listOf("60 Hz", "230 Hz", "910 Hz", "3.6 kHz", "14 kHz")
                    Column(
                        modifier = Modifier
                            .fillMaxWidth()
                            .verticalScroll(rememberScrollState()),
                        verticalArrangement = Arrangement.spacedBy(12.dp),
                    ) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Row(
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(12.dp),
                            ) {
                                Box(
                                    modifier = Modifier
                                        .size(42.dp)
                                        .clip(CircleShape)
                                        .background(ResonaWaveMint.copy(alpha = 0.16f))
                                        .border(0.8.dp, ResonaWaveMint.copy(alpha = 0.45f), CircleShape),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Icon(
                                        imageVector = Icons.Rounded.GraphicEq,
                                        contentDescription = null,
                                        tint = ResonaWaveMint,
                                        modifier = Modifier.size(21.dp),
                                    )
                                }
                                Column {
                                    Text("Equalizer", color = palette.textPrimary, fontSize = 18.sp, fontWeight = FontWeight.ExtraBold)
                                    Text(
                                        text = if (eqState.enabled) "${eqState.presetName} · Active" else "Disabled (Flat bypass)",
                                        color = palette.textMuted,
                                        fontSize = 12.sp,
                                    )
                                }
                            }
                            Switch(
                                checked = eqState.enabled,
                                onCheckedChange = { enabled -> ResonaAudioDsp.update(enabled = enabled) },
                                colors = SwitchDefaults.colors(
                                    checkedThumbColor = palette.ctaFg,
                                    checkedTrackColor = ResonaWaveMint,
                                ),
                            )
                        }

                        // Sound Profile Presets
                        val eqPresetScroll = androidx.compose.foundation.rememberScrollState()
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .horizontalEdgeFade(eqPresetScroll, fadeWidth = 22.dp)
                                .horizontalScroll(eqPresetScroll),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                        ) {
                            ResonaAudioDsp.presets.keys.forEach { preset ->
                                val selected = eqState.enabled && eqState.presetName == preset
                                Box(
                                    modifier = Modifier
                                        .height(34.dp)
                                        .clip(CircleShape)
                                        .background(if (selected) palette.ctaBg else palette.pillBg)
                                        .border(0.8.dp, if (selected) ResonaWaveMint else palette.subtleBorder, CircleShape)
                                        .clickable { ResonaAudioDsp.selectPreset(preset) }
                                        .padding(horizontal = 14.dp),
                                    contentAlignment = Alignment.Center,
                                ) {
                                    Text(
                                        text = preset,
                                        color = if (selected) palette.ctaFg else palette.textPrimary,
                                        fontSize = 12.5.sp,
                                        fontWeight = FontWeight.SemiBold,
                                    )
                                }
                            }
                        }

                        // 5-Band Parametric Faders
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(16.dp))
                                .background(palette.cardBg)
                                .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(16.dp))
                                .padding(horizontal = 14.dp, vertical = 10.dp),
                            verticalArrangement = Arrangement.spacedBy(4.dp),
                        ) {
                            bandLabels.forEachIndexed { idx, freq ->
                                val levelMb = eqState.bandLevelsMb.getOrElse(idx) { 0 }
                                var localMb by remember(levelMb) { mutableFloatStateOf(levelMb.toFloat()) }
                                val db = (localMb / 100f).roundToInt()
                                Row(
                                    modifier = Modifier.fillMaxWidth(),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(10.dp),
                                ) {
                                    Text(
                                        text = freq,
                                        color = palette.textMuted,
                                        fontSize = 12.sp,
                                        fontWeight = FontWeight.SemiBold,
                                        modifier = Modifier.size(width = 52.dp, height = 18.dp),
                                    )
                                    ResonaSheetSlider(
                                        value = localMb,
                                        onValueChange = {
                                            localMb = it
                                            ResonaAudioDsp.setBand(idx, it.roundToInt())
                                        },
                                        valueRange = -1200f..1200f,
                                        accentColor = if (eqState.enabled) ResonaWaveMint else palette.textMuted,
                                        modifier = Modifier.weight(1f),
                                    )
                                    Text(
                                        text = "${if (db > 0) "+" else ""}${db} dB",
                                        color = if (eqState.enabled && db != 0) ResonaWaveMint else palette.textMuted,
                                        fontSize = 11.5.sp,
                                        fontWeight = FontWeight.Bold,
                                        modifier = Modifier.size(width = 46.dp, height = 18.dp),
                                    )
                                }
                            }
                        }

                        // Bass Boost Slider Card
                        Column(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clip(RoundedCornerShape(16.dp))
                                .background(palette.cardBg)
                                .border(0.8.dp, palette.subtleBorder, RoundedCornerShape(16.dp))
                                .padding(horizontal = 14.dp, vertical = 10.dp),
                            verticalArrangement = Arrangement.spacedBy(2.dp),
                        ) {
                            val pct = (eqState.bassStrength / 10f).roundToInt()
                            Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text("Bass Boost", color = palette.textPrimary, fontSize = 13.5.sp, fontWeight = FontWeight.SemiBold)
                                Text("$pct%", color = ResonaWaveMint, fontSize = 13.sp, fontWeight = FontWeight.Bold)
                            }
                            ResonaSheetSlider(
                                value = eqState.bassStrength.toFloat(),
                                onValueChange = { ResonaAudioDsp.update(enabled = true, bassStrength = it.roundToInt()) },
                                valueRange = 0f..1000f,
                                accentColor = if (eqState.enabled) ResonaWaveMint else palette.textMuted,
                            )
                        }

                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.Start,
                            verticalAlignment = Alignment.CenterVertically,
                        ) {
                            FrostedPillButton("Reset Flat", compact = true) {
                                ResonaAudioDsp.selectPreset("Flat")
                            }
                        }
                    }
                }

                is ActiveBottomSheet.CreatePlaylist -> Unit
            }
            Spacer(modifier = Modifier.height(14.dp))
        }
    }
}

@Composable
private fun ResonaSheetSlider(
    value: Float,
    onValueChange: (Float) -> Unit,
    valueRange: ClosedFloatingPointRange<Float>,
    accentColor: Color,
    modifier: Modifier = Modifier,
) {
    val palette = currentGlassPalette()
    val span = (valueRange.endInclusive - valueRange.start).coerceAtLeast(0.001f)
    val fraction = ((value - valueRange.start) / span).coerceIn(0f, 1f)
    val latestOnChange by rememberUpdatedState(onValueChange)

    Box(
        modifier = modifier
            .fillMaxWidth()
            .height(26.dp)
            .pointerInput(valueRange) {
                detectTapGestures { offset ->
                    val frac = if (size.width > 0) (offset.x / size.width.toFloat()).coerceIn(0f, 1f) else 0f
                    latestOnChange(valueRange.start + frac * span)
                }
            }
            .pointerInput(valueRange) {
                detectHorizontalDragGestures { change, _ ->
                    change.consume()
                    val frac = if (size.width > 0) (change.position.x / size.width.toFloat()).coerceIn(0f, 1f) else 0f
                    latestOnChange(valueRange.start + frac * span)
                }
            },
        contentAlignment = Alignment.Center,
    ) {
        Canvas(modifier = Modifier.fillMaxSize()) {
            val trackH = 4.dp.toPx()
            val thumbR = 6.5.dp.toPx()
            val cy = size.height / 2f
            val corner = CornerRadius(trackH / 2f, trackH / 2f)

            drawRoundRect(
                color = palette.pillBg,
                topLeft = Offset(0f, cy - trackH / 2f),
                size = Size(size.width, trackH),
                cornerRadius = corner,
            )

            val fillW = (size.width * fraction).coerceAtLeast(0f)
            if (fillW > 0f) {
                drawRoundRect(
                    color = accentColor,
                    topLeft = Offset(0f, cy - trackH / 2f),
                    size = Size(fillW, trackH),
                    cornerRadius = corner,
                )
            }

            val cx = fillW.coerceIn(thumbR, (size.width - thumbR).coerceAtLeast(thumbR))
            drawCircle(
                color = accentColor,
                radius = thumbR,
                center = Offset(cx, cy),
            )
        }
    }
}

@Composable
private fun SheetTrackHeader(track: TrackItem, networkMonitor: NetworkMonitor) {
    val palette = currentGlassPalette()
    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        ResonaArtwork(
            url = track.thumbnailUrl,
            contentDescription = track.title,
            cornerRadius = 12.dp,
            networkMonitor = networkMonitor,
            modifier = Modifier.size(52.dp),
        )
        Column(modifier = Modifier.weight(1f)) {
            Text(track.title, color = palette.textPrimary, fontSize = 15.5.sp, fontWeight = FontWeight.Bold, maxLines = 1, overflow = TextOverflow.Ellipsis)
            Text(track.artistLine(), color = palette.textMuted, fontSize = 12.5.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
        }
    }
}

@Composable
private fun SheetActionRow(label: String, icon: ImageVector, onClick: () -> Unit) {
    val palette = currentGlassPalette()
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .clickable(onClick = onClick)
            .padding(horizontal = 6.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Icon(icon, contentDescription = null, tint = palette.textPrimary, modifier = Modifier.size(20.dp))
        Text(label, color = palette.textPrimary, fontSize = 14.5.sp, fontWeight = FontWeight.Medium)
    }
}
