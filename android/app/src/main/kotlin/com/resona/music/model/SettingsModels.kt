package com.resona.music.model

import kotlinx.serialization.Serializable

@Serializable
enum class AppThemeMode(val label: String) {
    DARK("Dark"),
    LIGHT("Light"),
    SYSTEM("System"),
}

@Serializable
enum class BackdropStyle(val label: String) {
    FROSTED_GLASS("Acrylic Glass"),
    OBSIDIAN_OLED("Pure Obsidian"),
    AMBIENT_GLOW("Ambient Glow"),
}

@Serializable
enum class AudioQualityPref(val label: String) {
    BEST_M4A("Best Audio"),
    BALANCED("Data Saver"),
}

enum class RepeatMode {
    OFF,
    ALL,
    ONE;

    fun cycle(): RepeatMode = when (this) {
        OFF -> ALL
        ALL -> ONE
        ONE -> OFF
    }
}

enum class MainTab(val label: String) {
    HOME("Home"),
    DISCOVER("Discover"),
    LIBRARY("Library"),
    LIKED("Liked"),
}

enum class DiscoverTab(val label: String) {
    ALL("All"),
    CHARTS("Charts"),
    MOODS("Moods"),
    GENRES("Genres"),
}

enum class LibraryTab(val label: String) {
    PLAYLISTS("Playlists"),
    SONGS("Songs"),
    DOWNLOADS("Downloads"),
    ALBUMS("Albums"),
    ARTISTS("Artists"),
    PODCASTS("Podcasts"),
    RECENT("Recently Played"),
}

enum class SearchFilter(val label: String, val apiParam: String?) {
    ALL("All", null),
    SONGS("Songs", "songs"),
    ALBUMS("Albums", "albums"),
    ARTISTS("Artists", "artists"),
    PLAYLISTS("Playlists", "playlists"),
    VIDEOS("Videos", "videos"),
    PODCASTS("Podcasts", "podcasts"),
}

enum class NowPlayingTab(val label: String) {
    PLAYER("Player"),
    LYRICS("Lyrics"),
    QUEUE("Queue"),
    ARTIST("Info"),
}

@Serializable
data class LocalPlaylist(
    val id: String,
    val title: String,
    val description: String? = null,
    val tracks: List<TrackItem> = emptyList(),
    val thumbnailUrl: String? = null,
    val updatedAt: Long = System.currentTimeMillis(),
) {
    fun toCard(): MediaCardItem {
        val count = tracks.size
        val countLabel = "$count song${if (count == 1) "" else "s"}"
        val desc = description?.trim().orEmpty()
        val subtitle = if (desc.isNotEmpty()) "$countLabel · $desc" else "Playlist · $countLabel"
        return MediaCardItem(
            kind = "playlist",
            id = id,
            title = title,
            subtitle = subtitle,
            thumbnailUrl = thumbnailUrl ?: tracks.firstOrNull { !it.thumbnailUrl.isNullOrBlank() }?.thumbnailUrl,
            browseId = id,
            playlistId = id,
        )
    }

    fun toDetail(): PlaylistDetailData = PlaylistDetailData(
        id = id,
        title = title,
        description = description,
        author = "Your Library",
        trackCount = tracks.size,
        privacy = "On Device",
        owned = true,
        thumbnailUrl = thumbnailUrl ?: tracks.firstOrNull { !it.thumbnailUrl.isNullOrBlank() }?.thumbnailUrl,
        tracks = tracks,
    )
}

@Serializable
data class LocalProfile(
    val displayName: String = "My Profile",
    val handle: String = "",
    val bio: String = "On-device library & smart recommendations",
    val avatarSeedColorHex: Long = 0xFF16E69DL,
)

@Serializable
data class AppConfig(
    val themeMode: AppThemeMode = AppThemeMode.DARK,
    val backdrop: BackdropStyle = BackdropStyle.FROSTED_GLASS,
    val dynamicAlbumAccent: Boolean = true,
    val prefetchNextTrack: Boolean = true,
    val autoplayRadio: Boolean = true,
    val persistentSlowRetry: Boolean = true,
    val allowExplicit: Boolean = true,
    val autoUpdate: Boolean = true,
    val audioQuality: AudioQualityPref = AudioQualityPref.BEST_M4A,
    val countryCode: String = "IN",
    val cacheLimitMb: Int = 1024,
    val profile: LocalProfile = LocalProfile(),
    val recentSearches: List<String> = emptyList(),
    val likedTracks: List<TrackItem> = emptyList(),
    val recentlyPlayed: List<TrackItem> = emptyList(),
    val localPlaylists: List<LocalPlaylist> = emptyList(),
    val savedAlbums: List<MediaCardItem> = emptyList(),
    val followedArtists: List<MediaCardItem> = emptyList(),
    val savedPodcasts: List<MediaCardItem> = emptyList(),
    val episodeProgressSeconds: Map<String, Long> = emptyMap(),
    val trackListenCounts: Map<String, Int> = emptyMap(),
    val engagedArtists: Map<String, Int> = emptyMap(),
    val skippedTrackIds: List<String> = emptyList(),
)

enum class StreamLoadStatus {
    IDLE,
    RESOLVING,
    BUFFERING,
    PLAYING,
    PAUSED,
    RETRYING_SLOW_NETWORK,
    ERROR,
}

data class EqualizerState(
    val enabled: Boolean = false,
    val presetName: String = "Flat",
    val bandLevelsMb: List<Int> = listOf(0, 0, 0, 0, 0),
    val bassStrength: Int = 0,
    val hardwareReady: Boolean = false,
)

data class PlaybackUiState(
    val activeTrack: TrackItem? = null,
    val queue: List<TrackItem> = emptyList(),
    val currentQueueIndex: Int = -1,
    val status: StreamLoadStatus = StreamLoadStatus.IDLE,
    val positionMs: Long = 0L,
    val bufferedMs: Long = 0L,
    val durationMs: Long = 0L,
    val repeatMode: RepeatMode = RepeatMode.OFF,
    val shuffleEnabled: Boolean = false,
    val sleepTimerRemainingMs: Long? = null,
    val audioSessionId: Int = 0,
    val manuallyQueuedIds: Set<String> = emptySet(),
    val streamInfo: ResolvedStreamInfo? = null,
    val errorMessage: String? = null,
) {
    val isLoadingOrBuffering: Boolean
        get() = status == StreamLoadStatus.RESOLVING ||
            status == StreamLoadStatus.BUFFERING ||
            status == StreamLoadStatus.RETRYING_SLOW_NETWORK

    val isPlaying: Boolean
        get() = status == StreamLoadStatus.PLAYING
}
