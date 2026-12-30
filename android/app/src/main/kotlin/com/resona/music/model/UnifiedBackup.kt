package com.resona.music.model

import kotlinx.serialization.SerialName
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlin.math.roundToInt

const val RESONA_BACKUP_FORMAT = "resona-backup"
const val RESONA_BACKUP_VERSION_V2 = 2
private const val SECONDS_TO_MILLIS_THRESHOLD = 10_000_000_000L

@Serializable
data class BackupArtistRefV2(
    val name: String = "",
    val id: String? = null,
)

@Serializable
data class BackupAlbumRefV2(
    val name: String = "",
    val id: String? = null,
)

@Serializable
data class BackupTrackItemV2(
    @SerialName("video_id") val videoId: String = "",
    val title: String = "",
    val artists: List<BackupArtistRefV2> = emptyList(),
    val album: BackupAlbumRefV2? = null,
    val duration: String? = null,
    @SerialName("duration_seconds") val durationSeconds: Long? = null,
    @SerialName("thumbnail_url") val thumbnailUrl: String? = null,
    @SerialName("is_explicit") val isExplicit: Boolean = false,
    @SerialName("like_status") val likeStatus: String? = null,
    @SerialName("set_video_id") val setVideoId: String? = null,
    @SerialName("playlist_id") val playlistId: String? = null,
    val plays: String? = null,
    @SerialName("result_type") val resultType: String = "song",
)

@Serializable
data class BackupMediaCardItemV2(
    val kind: String = "song",
    val id: String = "",
    val title: String = "",
    val subtitle: String = "",
    @SerialName("thumbnail_url") val thumbnailUrl: String? = null,
    @SerialName("browse_id") val browseId: String? = null,
    @SerialName("video_id") val videoId: String? = null,
    @SerialName("playlist_id") val playlistId: String? = null,
    val params: String? = null,
    @SerialName("is_explicit") val isExplicit: Boolean = false,
    val rank: String? = null,
    val trend: String? = null,
)

@Serializable
data class BackupLocalPlaylistV2(
    val id: String = "",
    val title: String = "",
    val description: String? = null,
    val tracks: List<BackupTrackItemV2> = emptyList(),
    @SerialName("thumbnail_url") val thumbnailUrl: String? = null,
    @SerialName("updated_at") val updatedAt: Long = 0L,
)

@Serializable
data class BackupLibraryV2(
    @SerialName("recent_searches") val recentSearches: List<String> = emptyList(),
    @SerialName("liked_tracks") val likedTracks: List<BackupTrackItemV2> = emptyList(),
    @SerialName("recently_played") val recentlyPlayed: List<BackupTrackItemV2> = emptyList(),
    @SerialName("local_playlists") val localPlaylists: List<BackupLocalPlaylistV2> = emptyList(),
    @SerialName("saved_albums") val savedAlbums: List<BackupMediaCardItemV2> = emptyList(),
    @SerialName("followed_artists") val followedArtists: List<BackupMediaCardItemV2> = emptyList(),
    @SerialName("saved_podcasts") val savedPodcasts: List<BackupMediaCardItemV2> = emptyList(),
)

@Serializable
data class BackupSettingsV2(
    @SerialName("theme_mode") val themeMode: String = "dark",
    @SerialName("dynamic_album_accent") val dynamicAlbumAccent: Boolean = true,
    @SerialName("prefetch_next_track") val prefetchNextTrack: Boolean = true,
    @SerialName("autoplay_radio") val autoplayRadio: Boolean = true,
    @SerialName("allow_explicit") val allowExplicit: Boolean = true,
    @SerialName("audio_quality") val audioQuality: String = "best",
    @SerialName("country_code") val countryCode: String = "IN",
)

@Serializable
data class BackupTasteV2(
    @SerialName("skipped_video_ids") val skippedVideoIds: List<String> = emptyList(),
    @SerialName("track_listen_counts") val trackListenCounts: Map<String, Int> = emptyMap(),
    @SerialName("engaged_artists") val engagedArtists: Map<String, Int> = emptyMap(),
    @SerialName("artist_scores") val artistScores: Map<String, Float> = emptyMap(),
    @SerialName("engaged_seeds") val engagedSeeds: List<BackupTrackItemV2> = emptyList(),
)

@Serializable
data class DesktopExtrasV2(
    val backdrop: String = "AcrylicBlur",
    val volume: Float = 0.78f,
    @SerialName("eq_enabled") val eqEnabled: Boolean = false,
    @SerialName("eq_preset") val eqPreset: String = "Flat",
    @SerialName("eq_bands_db") val eqBandsDb: List<Float> = emptyList(),
    @SerialName("bass_boost") val bassBoost: Float = 0f,
)

@Serializable
data class AndroidProfileV2(
    @SerialName("display_name") val displayName: String = "My Profile",
    val handle: String = "",
    val bio: String = "On-device library & smart recommendations",
    @SerialName("avatar_seed_color_hex") val avatarSeedColorHex: Long = 0xFF16E69DL,
)

@Serializable
data class AndroidExtrasV2(
    val backdrop: String = "FROSTED_GLASS",
    @SerialName("persistent_slow_retry") val persistentSlowRetry: Boolean = true,
    @SerialName("cache_limit_mb") val cacheLimitMb: Int = 1024,
    val profile: AndroidProfileV2 = AndroidProfileV2(),
    @SerialName("episode_progress_seconds") val episodeProgressSeconds: Map<String, Long> = emptyMap(),
)

@Serializable
data class BackupPlatformExtrasV2(
    val desktop: DesktopExtrasV2? = null,
    val android: AndroidExtrasV2? = null,
)

@Serializable
data class UnifiedBackupV2(
    val format: String = RESONA_BACKUP_FORMAT,
    val version: Int = RESONA_BACKUP_VERSION_V2,
    @SerialName("exported_at_epoch") val exportedAtEpoch: Long = 0L,
    @SerialName("source_platform") val sourcePlatform: String = "android",
    val library: BackupLibraryV2 = BackupLibraryV2(),
    val settings: BackupSettingsV2 = BackupSettingsV2(),
    val taste: BackupTasteV2 = BackupTasteV2(),
    @SerialName("platform_extras") val platformExtras: BackupPlatformExtrasV2 = BackupPlatformExtrasV2(),
)

// --- Legacy Desktop v1 DTOs ---

@Serializable
private data class LegacyDesktopConfigV1(
    @SerialName("dark_mode") val darkMode: Boolean = true,
    @SerialName("theme_mode") val themeMode: String? = null,
    @SerialName("dynamic_album_accent") val dynamicAlbumAccent: Boolean = true,
    @SerialName("prefetch_next_track") val prefetchNextTrack: Boolean = true,
    @SerialName("autoplay_radio") val autoplayRadio: Boolean = true,
    @SerialName("audio_quality") val audioQuality: String = "BestAvailable",
    @SerialName("country_code") val countryCode: String = "ZZ",
    @SerialName("recent_searches") val recentSearches: List<String> = emptyList(),
    @SerialName("liked_tracks") val likedTracks: List<BackupTrackItemV2> = emptyList(),
    @SerialName("recently_played") val recentlyPlayed: List<BackupTrackItemV2> = emptyList(),
    @SerialName("recent_played") val legacyRecentPlayed: List<BackupTrackItemV2> = emptyList(),
    @SerialName("local_playlists") val localPlaylists: List<BackupLocalPlaylistV2> = emptyList(),
    @SerialName("saved_albums") val savedAlbums: List<BackupMediaCardItemV2> = emptyList(),
    @SerialName("followed_artists") val followedArtists: List<BackupMediaCardItemV2> = emptyList(),
    @SerialName("saved_podcasts") val savedPodcasts: List<BackupMediaCardItemV2> = emptyList(),
)

@Serializable
private data class LegacyDesktopBackupV1(
    val format: String = RESONA_BACKUP_FORMAT,
    val version: Int = 1,
    @SerialName("exported_at_epoch") val exportedAtEpoch: Long = 0L,
    val config: LegacyDesktopConfigV1 = LegacyDesktopConfigV1(),
)

private val backupJson = Json {
    ignoreUnknownKeys = true
    prettyPrint = true
    encodeDefaults = true
}

private val ANDROID_LEGACY_KEYS = setOf(
    "themeMode",
    "likedTracks",
    "localPlaylists",
    "recentlyPlayed",
    "recentSearches",
    "savedAlbums",
    "followedArtists",
    "savedPodcasts",
    "profile",
    "audioQuality",
    "backdrop",
    "countryCode",
    "cacheLimitMb",
    "persistentSlowRetry",
    "episodeProgressSeconds",
    "trackListenCounts",
    "engagedArtists",
    "skippedTrackIds",
)

private val DESKTOP_LEGACY_KEYS = setOf(
    "dark_mode",
    "theme_mode",
    "liked_tracks",
    "local_playlists",
    "recently_played",
    "recent_played",
    "recent_searches",
    "saved_albums",
    "followed_artists",
    "saved_podcasts",
    "audio_quality",
    "eq_enabled",
    "eq_bands_db",
)

private fun normalizeToMillis(ts: Long): Long =
    if (ts in 1L until SECONDS_TO_MILLIS_THRESHOLD) ts * 1_000L else ts

private fun themeModeToCanonical(mode: AppThemeMode): String = when (mode) {
    AppThemeMode.DARK -> "dark"
    AppThemeMode.LIGHT -> "light"
    AppThemeMode.SYSTEM -> "system"
}

private fun parseThemeMode(raw: String, fallback: AppThemeMode): AppThemeMode =
    when (raw.trim().lowercase()) {
        "dark" -> AppThemeMode.DARK
        "light" -> AppThemeMode.LIGHT
        "system" -> AppThemeMode.SYSTEM
        else -> fallback
    }

private fun audioQualityToCanonical(q: AudioQualityPref): String = when (q) {
    AudioQualityPref.BEST_M4A -> "best"
    AudioQualityPref.BALANCED -> "balanced"
}

private fun parseAudioQuality(raw: String, fallback: AudioQualityPref): AudioQualityPref =
    when (raw.trim().lowercase()) {
        "best", "best_m4a", "bestavailable" -> AudioQualityPref.BEST_M4A
        "balanced" -> AudioQualityPref.BALANCED
        else -> fallback
    }

private fun parseBackdrop(raw: String, fallback: BackdropStyle): BackdropStyle =
    BackdropStyle.entries.firstOrNull { it.name.equals(raw.trim(), ignoreCase = true) } ?: fallback

private fun TrackItem.toV2() = BackupTrackItemV2(
    videoId = videoId,
    title = title,
    artists = artists.map { BackupArtistRefV2(name = it.name, id = it.id) },
    album = album?.let { BackupAlbumRefV2(name = it.name, id = it.id) },
    duration = duration,
    durationSeconds = durationSeconds,
    thumbnailUrl = thumbnailUrl,
    isExplicit = isExplicit,
    likeStatus = likeStatus,
    setVideoId = setVideoId,
    playlistId = playlistId,
    plays = plays,
    resultType = resultType,
)

private fun BackupTrackItemV2.toModel() = TrackItem(
    videoId = videoId,
    title = title,
    artists = artists.map { ArtistRef(name = it.name, id = it.id) },
    album = album?.let { AlbumRef(name = it.name, id = it.id) },
    duration = duration,
    durationSeconds = durationSeconds,
    thumbnailUrl = thumbnailUrl,
    isExplicit = isExplicit,
    likeStatus = likeStatus,
    setVideoId = setVideoId,
    playlistId = playlistId,
    plays = plays,
    resultType = resultType.ifBlank { "song" },
)

private fun MediaCardItem.toV2() = BackupMediaCardItemV2(
    kind = kind,
    id = id,
    title = title,
    subtitle = subtitle,
    thumbnailUrl = thumbnailUrl,
    browseId = browseId,
    videoId = videoId,
    playlistId = playlistId,
    params = params,
    isExplicit = isExplicit,
    rank = rank,
    trend = trend,
)

private fun BackupMediaCardItemV2.toModel() = MediaCardItem(
    kind = kind.ifBlank { "song" },
    id = id,
    title = title,
    subtitle = subtitle,
    thumbnailUrl = thumbnailUrl,
    browseId = browseId,
    videoId = videoId,
    playlistId = playlistId,
    params = params,
    isExplicit = isExplicit,
    rank = rank,
    trend = trend,
)

private fun LocalPlaylist.toV2() = BackupLocalPlaylistV2(
    id = id,
    title = title,
    description = description,
    tracks = tracks.map { it.toV2() },
    thumbnailUrl = thumbnailUrl,
    updatedAt = normalizeToMillis(updatedAt),
)

private fun BackupLocalPlaylistV2.toModel() = LocalPlaylist(
    id = id,
    title = title,
    description = description,
    tracks = tracks.map { it.toModel() },
    thumbnailUrl = thumbnailUrl,
    updatedAt = normalizeToMillis(updatedAt),
)

private fun buildArtistIdToNameMap(cfg: AppConfig): Map<String, String> {
    val map = mutableMapOf<String, String>()
    val allTracks = sequence {
        yieldAll(cfg.likedTracks)
        yieldAll(cfg.recentlyPlayed)
        cfg.localPlaylists.forEach { yieldAll(it.tracks) }
    }
    allTracks.forEach { track ->
        track.artists.forEach { artist ->
            val name = artist.name.trim().lowercase()
            val id = artist.id?.trim().orEmpty()
            if (id.isNotEmpty() && name.isNotEmpty() && name != "unknown artist") {
                map.putIfAbsent(id, name)
            }
        }
    }
    return map
}

private fun convertEngagedArtistsToScores(
    engaged: Map<String, Int>,
    idToName: Map<String, String>,
): Map<String, Float> {
    val out = mutableMapOf<String, Float>()
    engaged.forEach { (rawKey, count) ->
        val trimmed = rawKey.trim()
        if (trimmed.isEmpty()) return@forEach
        val resolved = idToName[trimmed] ?: run {
            if (trimmed.startsWith("UC") && trimmed.length >= 20) return@forEach
            trimmed.lowercase()
        }
        out[resolved] = ((out[resolved] ?: 0f) + count.toFloat()).coerceIn(-10f, 40f)
    }
    return out
}

private fun convertScoresToEngagedArtists(scores: Map<String, Float>): Map<String, Int> =
    scores.mapNotNull { (k, v) ->
        val key = k.trim()
        val count = v.roundToInt()
        if (key.isNotEmpty() && count > 0) key to count else null
    }.toMap()

fun buildUnifiedBackupV2(
    cfg: AppConfig,
    exportedAtEpochSecs: Long = System.currentTimeMillis() / 1_000L,
): UnifiedBackupV2 {
    val idToName = buildArtistIdToNameMap(cfg)
    return UnifiedBackupV2(
        format = RESONA_BACKUP_FORMAT,
        version = RESONA_BACKUP_VERSION_V2,
        exportedAtEpoch = exportedAtEpochSecs,
        sourcePlatform = "android",
        library = BackupLibraryV2(
            recentSearches = cfg.recentSearches,
            likedTracks = cfg.likedTracks.map { it.toV2() },
            recentlyPlayed = cfg.recentlyPlayed.map { it.toV2() },
            localPlaylists = cfg.localPlaylists.map { it.toV2() },
            savedAlbums = cfg.savedAlbums.map { it.toV2() },
            followedArtists = cfg.followedArtists.map { it.toV2() },
            savedPodcasts = cfg.savedPodcasts.map { it.toV2() },
        ),
        settings = BackupSettingsV2(
            themeMode = themeModeToCanonical(cfg.themeMode),
            dynamicAlbumAccent = cfg.dynamicAlbumAccent,
            prefetchNextTrack = cfg.prefetchNextTrack,
            autoplayRadio = cfg.autoplayRadio,
            allowExplicit = cfg.allowExplicit,
            audioQuality = audioQualityToCanonical(cfg.audioQuality),
            countryCode = cfg.countryCode,
        ),
        taste = BackupTasteV2(
            skippedVideoIds = cfg.skippedTrackIds,
            trackListenCounts = cfg.trackListenCounts,
            engagedArtists = cfg.engagedArtists,
            artistScores = convertEngagedArtistsToScores(cfg.engagedArtists, idToName),
            engagedSeeds = cfg.recentlyPlayed.take(20).map { it.toV2() },
        ),
        platformExtras = BackupPlatformExtrasV2(
            desktop = null,
            android = AndroidExtrasV2(
                backdrop = cfg.backdrop.name,
                persistentSlowRetry = cfg.persistentSlowRetry,
                cacheLimitMb = cfg.cacheLimitMb,
                profile = AndroidProfileV2(
                    displayName = cfg.profile.displayName,
                    handle = cfg.profile.handle,
                    bio = cfg.profile.bio,
                    avatarSeedColorHex = cfg.profile.avatarSeedColorHex,
                ),
                episodeProgressSeconds = cfg.episodeProgressSeconds,
            ),
        ),
    )
}

fun encodeUnifiedBackupV2(cfg: AppConfig): String =
    backupJson.encodeToString(UnifiedBackupV2.serializer(), buildUnifiedBackupV2(cfg))

private const val MAX_BACKUP_BYTES = 25 * 1024 * 1024

fun decodeBackupIntoAppConfig(raw: String, current: AppConfig): AppConfig {
    if (raw.toByteArray(Charsets.UTF_8).size > MAX_BACKUP_BYTES) {
        throw IllegalArgumentException("Backup file exceeds maximum allowed size")
    }
    val root: JsonObject = backupJson.parseToJsonElement(raw).jsonObject
    val version = root["version"]?.jsonPrimitive?.intOrNull
    val format = root["format"]?.jsonPrimitive?.contentOrNull

    // 1. Unified v2 format
    if (version == RESONA_BACKUP_VERSION_V2 && (format == RESONA_BACKUP_FORMAT || "library" in root)) {
        val payload = backupJson.decodeFromString(UnifiedBackupV2.serializer(), raw)
        val androidExtras = payload.platformExtras.android
        val nextTheme = parseThemeMode(payload.settings.themeMode, current.themeMode)
        val nextQuality = parseAudioQuality(payload.settings.audioQuality, current.audioQuality)
        val nextCountry = payload.settings.countryCode.trim().ifEmpty { current.countryCode }

        val nextEngaged = if (payload.taste.engagedArtists.isNotEmpty()) {
            payload.taste.engagedArtists
        } else {
            convertScoresToEngagedArtists(payload.taste.artistScores)
        }
        val nextTrackCounts = when {
            payload.taste.trackListenCounts.isNotEmpty() -> payload.taste.trackListenCounts
            !payload.sourcePlatform.equals("android", ignoreCase = true) -> current.trackListenCounts
            else -> emptyMap()
        }

        val nextProfile = if (androidExtras != null) {
            LocalProfile(
                displayName = androidExtras.profile.displayName,
                handle = androidExtras.profile.handle,
                bio = androidExtras.profile.bio,
                avatarSeedColorHex = androidExtras.profile.avatarSeedColorHex,
            )
        } else {
            current.profile
        }

        return current.copy(
            themeMode = nextTheme,
            backdrop = if (androidExtras != null) parseBackdrop(androidExtras.backdrop, current.backdrop) else current.backdrop,
            dynamicAlbumAccent = payload.settings.dynamicAlbumAccent,
            prefetchNextTrack = payload.settings.prefetchNextTrack,
            autoplayRadio = payload.settings.autoplayRadio,
            persistentSlowRetry = true,
            allowExplicit = payload.settings.allowExplicit,
            audioQuality = nextQuality,
            countryCode = nextCountry,
            cacheLimitMb = androidExtras?.cacheLimitMb ?: current.cacheLimitMb,
            profile = nextProfile,
            recentSearches = payload.library.recentSearches,
            likedTracks = payload.library.likedTracks.map { it.toModel() },
            recentlyPlayed = payload.library.recentlyPlayed.map { it.toModel() },
            localPlaylists = payload.library.localPlaylists.map { it.toModel() },
            savedAlbums = payload.library.savedAlbums.map { it.toModel() },
            followedArtists = payload.library.followedArtists.map { it.toModel() },
            savedPodcasts = payload.library.savedPodcasts.map { it.toModel() },
            episodeProgressSeconds = androidExtras?.episodeProgressSeconds ?: current.episodeProgressSeconds,
            trackListenCounts = nextTrackCounts,
            engagedArtists = nextEngaged,
            skippedTrackIds = payload.taste.skippedVideoIds,
        )
    }

    // 2. Legacy Desktop v1 envelope
    if (format == RESONA_BACKUP_FORMAT && "config" in root) {
        val legacy = backupJson.decodeFromString(LegacyDesktopBackupV1.serializer(), raw)
        return applyLegacyDesktopConfig(legacy.config, current)
    }

    // 3. Raw Desktop config.json
    if (DESKTOP_LEGACY_KEYS.any { it in root }) {
        val legacy = backupJson.decodeFromString(LegacyDesktopConfigV1.serializer(), raw)
        return applyLegacyDesktopConfig(legacy, current)
    }

    // 4. Legacy Android raw camelCase AppConfig
    if (ANDROID_LEGACY_KEYS.any { it in root }) {
        return backupJson.decodeFromString(AppConfig.serializer(), raw)
    }

    throw IllegalArgumentException("Unrecognized Resona backup format")
}

private fun applyLegacyDesktopConfig(legacy: LegacyDesktopConfigV1, current: AppConfig): AppConfig {
    val themeMode = legacy.themeMode?.let { parseThemeMode(it, current.themeMode) }
        ?: if (legacy.darkMode) AppThemeMode.DARK else AppThemeMode.LIGHT
    val recent = legacy.recentlyPlayed.ifEmpty { legacy.legacyRecentPlayed }
    return current.copy(
        themeMode = themeMode,
        dynamicAlbumAccent = legacy.dynamicAlbumAccent,
        prefetchNextTrack = legacy.prefetchNextTrack,
        autoplayRadio = legacy.autoplayRadio,
        audioQuality = parseAudioQuality(legacy.audioQuality, current.audioQuality),
        countryCode = legacy.countryCode.trim().ifEmpty { current.countryCode },
        recentSearches = legacy.recentSearches,
        likedTracks = legacy.likedTracks.map { it.toModel() },
        recentlyPlayed = recent.map { it.toModel() },
        localPlaylists = legacy.localPlaylists.map { it.toModel() },
        savedAlbums = legacy.savedAlbums.map { it.toModel() },
        followedArtists = legacy.followedArtists.map { it.toModel() },
        savedPodcasts = legacy.savedPodcasts.map { it.toModel() },
    )
}
