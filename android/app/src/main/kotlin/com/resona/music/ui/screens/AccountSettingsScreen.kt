package com.resona.music.ui.screens

import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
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
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.rounded.KeyboardArrowRight
import androidx.compose.material.icons.rounded.DeleteOutline
import androidx.compose.material.icons.rounded.Download
import androidx.compose.material.icons.rounded.Edit
import androidx.compose.material.icons.rounded.FileUpload
import androidx.compose.material.icons.rounded.GraphicEq
import androidx.compose.material.icons.rounded.LibraryMusic
import androidx.compose.material.icons.rounded.Timer
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.resona.music.BuildConfig
import com.resona.music.model.AppConfig
import com.resona.music.model.AppThemeMode
import com.resona.music.model.AudioQualityPref
import com.resona.music.model.BackdropStyle
import com.resona.music.player.ReleaseUpdateInfo
import com.resona.music.player.ResonaUpdater
import com.resona.music.player.UpdateState
import com.resona.music.ui.components.FrostedPillButton
import com.resona.music.ui.components.GlassCard
import com.resona.music.ui.components.PageBackPill
import com.resona.music.ui.components.SegmentedGlassTabs
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.ui.theme.currentGlassPalette

@OptIn(ExperimentalLayoutApi::class)
@Composable
fun AccountSettingsScreen(
    config: AppConfig,
    audioCacheMb: Float,
    imageCacheMb: Float,
    bottomPadding: Dp,
    onBack: () -> Unit,
    onOpenLibrary: () -> Unit,
    onUpdateProfile: (String, String) -> Unit,
    onClearRecent: () -> Unit,
    onSetThemeMode: (AppThemeMode) -> Unit,
    onSetBackdrop: (BackdropStyle) -> Unit,
    onSetDynamicAccent: (Boolean) -> Unit,
    onSetAudioQuality: (AudioQualityPref) -> Unit,
    onSetPrefetch: (Boolean) -> Unit,
    onSetAutoplayRadio: (Boolean) -> Unit,
    onSetAllowExplicit: (Boolean) -> Unit = {},
    onOpenEqualizer: () -> Unit,
    onOpenSleepTimer: () -> Unit,
    onExportJson: () -> String,
    onImportJson: (String) -> Unit,
    onShowToast: (String) -> Unit,
    onClearAudioCache: () -> Unit,
    onClearImageCache: () -> Unit,
    downloadsMb: Float = 0f,
    downloadsCount: Int = 0,
    onClearDownloads: () -> Unit = {},
    updateState: UpdateState = UpdateState.Idle,
    onSetAutoUpdate: (Boolean) -> Unit = {},
    onCheckUpdates: () -> Unit = {},
    onDownloadUpdate: (ReleaseUpdateInfo) -> Unit = {},
    onInstallUpdate: () -> Unit = {},
) {
    val palette = currentGlassPalette()
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var cacheRefreshTick by remember { mutableIntStateOf(0) }
    var editingProfile by remember { mutableStateOf(false) }

    val saveBackupLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.CreateDocument("application/json"),
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch(Dispatchers.IO) {
            val payload = onExportJson()
            val ok = runCatching {
                context.contentResolver.openOutputStream(uri)?.use { out ->
                    out.write(payload.toByteArray(Charsets.UTF_8))
                }
            }.isSuccess
            withContext(Dispatchers.Main) {
                onShowToast(if (ok) "Backup file saved cleanly!" else "Failed to save backup file")
            }
        }
    }

    val restoreBackupLauncher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.OpenDocument(),
    ) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        scope.launch(Dispatchers.IO) {
            val raw = runCatching {
                context.contentResolver.openInputStream(uri)?.bufferedReader(Charsets.UTF_8)?.use { it.readText() }
            }.getOrNull()
            withContext(Dispatchers.Main) {
                if (!raw.isNullOrBlank()) {
                    onImportJson(raw)
                } else {
                    onShowToast("Could not read selected backup file")
                }
            }
        }
    }

    val stats = listOf(
        "Playlists" to config.localPlaylists.size,
        "Songs" to (config.likedTracks.size + config.recentlyPlayed.size),
        "Albums" to config.savedAlbums.size,
        "Artists" to config.followedArtists.size,
        "Podcasts" to config.savedPodcasts.size,
        "Recent" to config.recentlyPlayed.size,
    )

    LazyColumn(
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(start = 16.dp, end = 16.dp, top = 10.dp, bottom = bottomPadding + 16.dp),
        verticalArrangement = Arrangement.spacedBy(16.dp),
    ) {
        item {
            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                PageBackPill(onBack = onBack)
                Text("Account & Settings", color = palette.textPrimary, fontSize = 27.sp, fontWeight = FontWeight.ExtraBold)
                Text(
                    "Manage your on-device profile, appearance, playback engine, and offline caches",
                    color = palette.textMuted,
                    fontSize = 13.sp,
                )
            }
        }

        // Account & Library Sync Card
        item(key = "set-account") {
            GlassCard {
                Column(modifier = Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(14.dp)) {
                    Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                        Box(
                            modifier = Modifier
                                .size(52.dp)
                                .clip(CircleShape)
                                .background(palette.pillActiveBg)
                                .border(1.dp, palette.specularBorder, CircleShape),
                            contentAlignment = Alignment.Center,
                        ) {
                            Text(
                                text = config.profile.displayName.take(1).uppercase(),
                                color = palette.textPrimary,
                                fontSize = 20.sp,
                                fontWeight = FontWeight.Bold,
                            )
                        }
                        Column(modifier = Modifier.weight(1f)) {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text(config.profile.displayName, color = palette.textPrimary, fontSize = 17.sp, fontWeight = FontWeight.Bold)
                                Box(
                                    modifier = Modifier
                                        .clip(CircleShape)
                                        .background(ResonaWaveMint.copy(alpha = 0.14f))
                                        .padding(horizontal = 8.dp, vertical = 2.dp),
                                ) {
                                    Text("On Device", color = ResonaWaveMint, fontSize = 10.5.sp, fontWeight = FontWeight.SemiBold)
                                }
                            }
                        }
                        FrostedPillButton("Edit", leadingIcon = Icons.Rounded.Edit) { editingProfile = true }
                    }

                    Text(
                        "Library syncs locally on this device.",
                        color = palette.textMuted,
                        fontSize = 12.5.sp,
                    )

                    FrostedPillButton("Open Library", leadingIcon = Icons.Rounded.LibraryMusic, primary = true, onClick = onOpenLibrary)

                    HorizontalDivider(color = palette.subtleBorder)

                    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                        Text("Backup & Restore", color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.Bold)
                        Text(
                            "Save a cross-platform .json backup file (works on Android & Desktop) to Downloads or Google Drive. Tap Import Backup anytime to restore your likes, playlists, history & settings.",
                            color = palette.textMuted,
                            fontSize = 12.sp,
                        )
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(10.dp),
                        ) {
                            FrostedPillButton(
                                text = "Save Backup",
                                leadingIcon = Icons.Rounded.Download,
                                modifier = Modifier.weight(1f),
                            ) {
                                val stamp = SimpleDateFormat("yyyy-MM-dd", Locale.US).format(Date())
                                saveBackupLauncher.launch("Resona-Backup-$stamp.json")
                            }
                            FrostedPillButton(
                                text = "Import Backup",
                                leadingIcon = Icons.Rounded.FileUpload,
                                modifier = Modifier.weight(1f),
                            ) {
                                restoreBackupLauncher.launch(arrayOf("application/json", "text/plain", "*/*"))
                            }
                        }
                    }

                    HorizontalDivider(color = palette.subtleBorder)

                    FlowRow(
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp),
                    ) {
                        stats.forEach { (label, count) ->
                            Row(
                                modifier = Modifier
                                    .clip(CircleShape)
                                    .background(palette.pillBg)
                                    .border(1.dp, palette.subtleBorder, CircleShape)
                                    .padding(horizontal = 11.dp, vertical = 5.dp),
                                horizontalArrangement = Arrangement.spacedBy(5.dp),
                            ) {
                                Text(count.toString(), color = palette.textPrimary, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                                Text(label, color = palette.textMuted, fontSize = 12.sp)
                            }
                        }
                    }
                }
            }
        }

        // Appearance
        item(key = "set-appearance") {
            GlassCard {
                Column(modifier = Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text("Appearance", color = palette.textPrimary, fontSize = 16.sp, fontWeight = FontWeight.Bold)
                    Text("Theme Mode", color = palette.textMuted, fontSize = 12.5.sp)
                    SegmentedGlassTabs(
                        labels = AppThemeMode.entries.map { it.label },
                        selectedIndex = config.themeMode.ordinal,
                        onSelect = { idx -> onSetThemeMode(AppThemeMode.entries[idx]) },
                        scrollable = false,
                    )
                    Text("Glass Backdrop", color = palette.textMuted, fontSize = 12.5.sp)
                    SegmentedGlassTabs(
                        labels = listOf("Acrylic", "Obsidian", "Glow"),
                        selectedIndex = config.backdrop.ordinal,
                        onSelect = { idx -> onSetBackdrop(BackdropStyle.entries[idx]) },
                        scrollable = false,
                    )
                    SettingToggleRow(
                        title = "Dynamic Album Accent & Glow",
                        subtitle = "Tint ambient background from active cover art",
                        checked = config.dynamicAlbumAccent,
                        onCheckedChange = onSetDynamicAccent,
                    )
                }
            }
        }

        // Playback & Engine
        item(key = "set-playback") {
            GlassCard {
                Column(modifier = Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                    Text("Playback & Audio", color = palette.textPrimary, fontSize = 16.sp, fontWeight = FontWeight.Bold)
                    Text("Stream Quality", color = palette.textMuted, fontSize = 12.5.sp)
                    SegmentedGlassTabs(
                        labels = AudioQualityPref.entries.map { it.label },
                        selectedIndex = config.audioQuality.ordinal,
                        onSelect = { idx -> onSetAudioQuality(AudioQualityPref.entries[idx]) },
                    )
                    SettingToggleRow(
                        title = "Pre-fetch Next Track",
                        subtitle = "Prepare upcoming track for faster skips",
                        checked = config.prefetchNextTrack,
                        onCheckedChange = onSetPrefetch,
                    )
                    SettingToggleRow(
                        title = "Autoplay Recommendations",
                        subtitle = "Queue similar tracks automatically",
                        checked = config.autoplayRadio,
                        onCheckedChange = onSetAutoplayRadio,
                    )
                    SettingToggleRow(
                        title = "Allow Explicit Content",
                        subtitle = "Show explicit tracks in search and radio",
                        checked = config.allowExplicit,
                        onCheckedChange = onSetAllowExplicit,
                    )
                    HorizontalDivider(color = palette.subtleBorder)
                    SettingActionRow("Equalizer", "Tune presets and bass boost", Icons.Rounded.GraphicEq, onOpenEqualizer)
                    SettingActionRow("Sleep Timer", "Auto-pause playback after countdown", Icons.Rounded.Timer, onOpenSleepTimer)
                }
            }
        }

        // Updates
        item(key = "set-updates") {
            GlassCard {
                Column(modifier = Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically,
                    ) {
                        Text("Updates", color = palette.textPrimary, fontSize = 16.sp, fontWeight = FontWeight.Bold)
                        Text(
                            "v${BuildConfig.VERSION_NAME}",
                            color = palette.textMuted,
                            fontSize = 12.5.sp,
                            fontWeight = FontWeight.Medium,
                        )
                    }
                    SettingToggleRow(
                        title = "Auto-Update",
                        subtitle = if (ResonaUpdater.isReleaseBuild) {
                            "Download updates automatically"
                        } else {
                            "Dev build — release checks off"
                        },
                        checked = config.autoUpdate,
                        onCheckedChange = onSetAutoUpdate,
                    )
                    if (ResonaUpdater.isReleaseBuild) {
                        HorizontalDivider(color = palette.subtleBorder)
                        when (updateState) {
                            is UpdateState.Available -> Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text("Update available: v${updateState.info.version}", color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                                    Text("Ready to download", color = palette.textMuted, fontSize = 12.sp)
                                }
                                FrostedPillButton("Download", primary = true, onClick = { onDownloadUpdate(updateState.info) })
                            }
                            is UpdateState.Downloading -> Column(verticalArrangement = Arrangement.spacedBy(6.dp)) {
                                Text(
                                    "Downloading v${updateState.info.version} (${updateState.percent}%)",
                                    color = palette.textPrimary,
                                    fontSize = 13.5.sp,
                                    fontWeight = FontWeight.SemiBold,
                                )
                                Box(
                                    modifier = Modifier
                                        .fillMaxWidth()
                                        .height(6.dp)
                                        .clip(CircleShape)
                                        .background(palette.subtleBorder),
                                ) {
                                    Box(
                                        modifier = Modifier
                                            .fillMaxWidth(updateState.percent.coerceIn(0, 100) / 100f)
                                            .height(6.dp)
                                            .clip(CircleShape)
                                            .background(ResonaWaveMint),
                                    )
                                }
                            }
                            is UpdateState.ReadyToInstall -> Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Column(modifier = Modifier.weight(1f)) {
                                    Text("Ready to install: v${updateState.info.version}", color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                                    Text("Tap to update and restart", color = palette.textMuted, fontSize = 12.sp)
                                }
                                FrostedPillButton("Install", primary = true, onClick = onInstallUpdate)
                            }
                            is UpdateState.Checking -> Text("Checking for updates...", color = palette.textMuted, fontSize = 12.5.sp)
                            is UpdateState.Error -> Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text(updateState.message, color = palette.textMuted, fontSize = 12.5.sp, modifier = Modifier.weight(1f))
                                FrostedPillButton("Retry", onClick = onCheckUpdates)
                            }
                            UpdateState.Idle -> Row(
                                modifier = Modifier.fillMaxWidth(),
                                horizontalArrangement = Arrangement.SpaceBetween,
                                verticalAlignment = Alignment.CenterVertically,
                            ) {
                                Text("You're up to date", color = palette.textMuted, fontSize = 12.5.sp)
                                FrostedPillButton("Check", onClick = onCheckUpdates)
                            }
                        }
                    }
                }
            }
        }

        // Storage & Cache
        item(key = "set-storage-$cacheRefreshTick") {
            GlassCard {
                Column(modifier = Modifier.fillMaxWidth().padding(16.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text("Storage & Cache", color = palette.textPrimary, fontSize = 16.sp, fontWeight = FontWeight.Bold)
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column {
                            Text("Audio Stream Cache", color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                            Text("${"%.1f".format(audioCacheMb)} MB stored", color = palette.textMuted, fontSize = 12.sp)
                        }
                        FrostedPillButton("Clear", leadingIcon = Icons.Rounded.DeleteOutline) {
                            onClearAudioCache()
                            cacheRefreshTick++
                        }
                    }
                    HorizontalDivider(color = palette.subtleBorder)
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column {
                            Text("Artwork Cache", color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                            Text("${"%.1f".format(imageCacheMb)} MB stored", color = palette.textMuted, fontSize = 12.sp)
                        }
                        FrostedPillButton("Clear", leadingIcon = Icons.Rounded.DeleteOutline) {
                            onClearImageCache()
                            cacheRefreshTick++
                        }
                    }
                    HorizontalDivider(color = palette.subtleBorder)
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column {
                            Text("Downloads", color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                            Text(
                                "${"%.1f".format(downloadsMb)} MB · $downloadsCount ${if (downloadsCount == 1) "song" else "songs"}",
                                color = palette.textMuted,
                                fontSize = 12.sp,
                            )
                        }
                        FrostedPillButton("Clear", leadingIcon = Icons.Rounded.DeleteOutline) {
                            onClearDownloads()
                            cacheRefreshTick++
                        }
                    }
                    HorizontalDivider(color = palette.subtleBorder)
                    Row(modifier = Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Column {
                            Text("Playback History", color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
                            Text(
                            "${config.recentlyPlayed.size} ${if (config.recentlyPlayed.size == 1) "entry" else "entries"}",
                            color = palette.textMuted,
                            fontSize = 12.sp,
                        )
                        }
                        FrostedPillButton("Clear", leadingIcon = Icons.Rounded.DeleteOutline, onClick = onClearRecent)
                    }
                }
            }
        }

        item { Spacer(modifier = Modifier.height(bottomPadding)) }
    }

    if (editingProfile) {
        var nameDraft by remember { mutableStateOf(config.profile.displayName) }
        AlertDialog(
            onDismissRequest = { editingProfile = false },
            containerColor = palette.sheetBg,
            title = { Text("Edit Local Profile", color = palette.textPrimary, fontWeight = FontWeight.Bold) },
            text = {
                OutlinedTextField(value = nameDraft, onValueChange = { nameDraft = it }, label = { Text("Profile Name") }, singleLine = true)
            },
            confirmButton = {
                TextButton(onClick = {
                    onUpdateProfile(nameDraft, "")
                    editingProfile = false
                }) { Text("Save", color = ResonaWaveMint, fontWeight = FontWeight.Bold) }
            },
            dismissButton = {
                TextButton(onClick = { editingProfile = false }) { Text("Cancel", color = palette.textMuted) }
            },
        )
    }
}

@Composable
private fun SettingToggleRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit,
) {
    val palette = currentGlassPalette()
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .padding(vertical = 4.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Column(modifier = Modifier.weight(1f).padding(end = 12.dp)) {
            Text(title, color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
            Text(subtitle, color = palette.textMuted, fontSize = 12.sp)
        }
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange,
            colors = SwitchDefaults.colors(
                checkedThumbColor = palette.ctaFg,
                checkedTrackColor = ResonaWaveMint,
                uncheckedThumbColor = palette.textMuted,
                uncheckedTrackColor = palette.pillBg,
            ),
        )
    }
}

@Composable
private fun SettingActionRow(
    title: String,
    subtitle: String,
    icon: androidx.compose.ui.graphics.vector.ImageVector,
    onClick: () -> Unit,
) {
    val palette = currentGlassPalette()
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(12.dp))
            .clickable(onClick = onClick)
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Icon(icon, contentDescription = null, tint = palette.textPrimary, modifier = Modifier.size(20.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(title, color = palette.textPrimary, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
            Text(subtitle, color = palette.textMuted, fontSize = 12.sp)
        }
        Icon(Icons.AutoMirrored.Rounded.KeyboardArrowRight, contentDescription = null, tint = palette.textMuted)
    }
}
