package com.resona.music.model

import kotlinx.serialization.Serializable

@Serializable
data class ArtistRef(
    val name: String = "",
    val id: String? = null,
)

@Serializable
data class AlbumRef(
    val name: String = "",
    val id: String? = null,
)

@Serializable
data class TrackItem(
    val videoId: String = "",
    val title: String = "",
    val artists: List<ArtistRef> = emptyList(),
    val album: AlbumRef? = null,
    val duration: String? = null,
    val durationSeconds: Long? = null,
    val thumbnailUrl: String? = null,
    val isExplicit: Boolean = false,
    val likeStatus: String? = null,
    val setVideoId: String? = null,
    val playlistId: String? = null,
    val plays: String? = null,
    val resultType: String = "song",
) {
    fun artistLine(): String {
        if (artists.isEmpty()) return "Unknown Artist"
        val cleaned = artists.mapNotNull { ref ->
            stripPlayStatsText(ref.name).takeIf { it.isNotBlank() }
        }
        return cleaned.joinToString(", ").ifBlank { "Unknown Artist" }
    }

    val isOfficialMusic: Boolean
        get() = resultType.equals("song", ignoreCase = true) ||
            resultType.equals("music", ignoreCase = true) ||
            resultType.isBlank()
}

private val PLAY_STATS_REGEX = Regex(
    """(?i)\s*[•·]\s*[\d.,]+\s*[KMBT]?\s*(?:plays?|views?|monthly listeners?|monthly audience|audience|listeners?|subscribers?|watching)\b.*|\b[\d.,]+\s*[KMBT]?\s*(?:plays?|views?|monthly listeners?|monthly audience|audience|listeners?|subscribers?|watching)\b""",
)

private val SAFE_VIDEO_ID_REGEX = Regex("^[A-Za-z0-9_-]{4,64}$")

fun isValidVideoId(raw: String?): Boolean =
    !raw.isNullOrBlank() && SAFE_VIDEO_ID_REGEX.matches(raw.trim())

fun isSafeHttpsUrl(raw: String?): Boolean {
    val clean = raw?.trim().orEmpty()
    return clean.startsWith("https://", ignoreCase = true) && !clean.contains('\n') && !clean.contains('\r')
}

fun stripPlayStatsText(raw: String): String =
    raw.replace(PLAY_STATS_REGEX, "")
        .split('•', '·')
        .map { it.trim() }
        .filter { seg ->
            seg.isNotEmpty() &&
                !seg.matches(Regex("""(?i).*?\b(plays?|views?|monthly audience|audience|listeners?|subscribers?)\b.*"""))
        }
        .joinToString(" · ")
        .trim(',', ' ', '·', '•')

private val NOISE_SUFFIX_REGEX = Regex(
    """(?i)\s*[\(\[]\s*(?:official\s*(?:music\s*)?(?:video|audio|lyric\s*video|lyrics|visualizer|hd|4k)|lyric(?:s|\s*video)?|audio|full\s*(?:song|video|audio)|explicit|hd|4k|hq|mv|music\s*video|video\s*song|with\s*lyrics)\s*[\)\]]""",
)
private val CLEAN_EDIT_REGEX = Regex("""(?i)[\(\[]\s*(?:clean|radio\s*edit|edited)\s*[\)\]]|\bclean\s+version\b""")

fun isCleanEditTitle(title: String): Boolean = CLEAN_EDIT_REGEX.containsMatchIn(title)

fun canonicalTrackKey(title: String, artists: List<ArtistRef>): String {
    var normTitle = title.lowercase()
    while (true) {
        val stripped = normTitle.replace(NOISE_SUFFIX_REGEX, " ")
        if (stripped == normTitle) break
        normTitle = stripped
    }
    normTitle = normTitle
        .replace(Regex("""\b(?:feat\.?|ft\.?)\s+[^(\[]+"""), " ")
        .replace(Regex("""[^a-z0-9\p{L}\p{N}]+"""), " ")
        .trim()
    val primaryArtist = artists.firstOrNull()?.name.orEmpty()
        .lowercase()
        .replace(Regex("""[^a-z0-9\p{L}\p{N}]+"""), " ")
        .trim()
        .split(" ")
        .take(2)
        .joinToString(" ")
    return "$normTitle|$primaryArtist"
}

@Serializable
data class MediaCardItem(
    val kind: String = "song",
    val id: String = "",
    val title: String = "",
    val subtitle: String = "",
    val thumbnailUrl: String? = null,
    val browseId: String? = null,
    val videoId: String? = null,
    val playlistId: String? = null,
    val params: String? = null,
    val isExplicit: Boolean = false,
    val rank: String? = null,
    val trend: String? = null,
)

fun isSingleReleaseCard(card: MediaCardItem): Boolean {
    val isAlbumLike = card.kind.equals("album", ignoreCase = true) ||
        card.browseId?.startsWith("MPRE", ignoreCase = true) == true
    if (!isAlbumLike) return false
    return card.subtitle.split('•', '·')
        .any { it.trim().equals("Single", ignoreCase = true) }
}

@Serializable
data class CatalogShelf(
    val title: String = "",
    val browseId: String? = null,
    val params: String? = null,
    val items: List<MediaCardItem> = emptyList(),
    val tracks: List<TrackItem> = emptyList(),
)

@Serializable
data class MoodItem(
    val title: String = "",
    val params: String = "",
    val subtitle: String = "",
    val colorHex: Long = 0xFF16E69DL,
)

@Serializable
data class MoodCategoryGroup(
    val title: String = "",
    val items: List<MoodItem> = emptyList(),
)

@Serializable
data class ExploreData(
    val country: String = "IN",
    val chartSongs: List<TrackItem> = emptyList(),
    val chartVideos: List<MediaCardItem> = emptyList(),
    val chartArtists: List<MediaCardItem> = emptyList(),
    val trending: List<TrackItem> = emptyList(),
    val moodGroups: List<MoodCategoryGroup> = emptyList(),
)

@Serializable
data class SearchResponseData(
    val query: String = "",
    val filter: String? = null,
    val topResult: MediaCardItem? = null,
    val topTrack: TrackItem? = null,
    val tracks: List<TrackItem> = emptyList(),
    val videos: List<TrackItem> = emptyList(),
    val albums: List<MediaCardItem> = emptyList(),
    val artists: List<MediaCardItem> = emptyList(),
    val playlists: List<MediaCardItem> = emptyList(),
    val podcasts: List<MediaCardItem> = emptyList(),
)

@Serializable
data class AlbumDetailData(
    val browseId: String = "",
    val title: String = "",
    val subtitle: String = "",
    val albumType: String? = null,
    val description: String? = null,
    val year: String? = null,
    val trackCount: Int = 0,
    val duration: String? = null,
    val thumbnailUrl: String? = null,
    val audioPlaylistId: String? = null,
    val artists: List<ArtistRef> = emptyList(),
    val tracks: List<TrackItem> = emptyList(),
) {
    fun artistLine(): String =
        if (artists.isEmpty()) subtitle.ifBlank { "Artist" }
        else artists.joinToString(", ") { it.name }

    fun releaseTypeLabel(): String {
        val explicit = albumType?.trim().orEmpty()
        if (explicit.isNotEmpty()) return explicit
        val fromSub = subtitle.split('•', '·')
            .map { it.trim() }
            .firstOrNull { seg ->
                seg.equals("Single", true) || seg.equals("EP", true) || seg.equals("Album", true)
            }
        if (fromSub != null) return if (fromSub.equals("EP", true)) "EP" else fromSub.replaceFirstChar { it.uppercase() }
        return if (tracks.size == 1 || trackCount == 1) "Single" else "Album"
    }

    fun isSingleTrack(): Boolean = tracks.size == 1 || (tracks.isEmpty() && trackCount == 1)

    fun downloadButtonLabel(): String = when {
        isSingleTrack() -> "Download"
        releaseTypeLabel().equals("EP", ignoreCase = true) -> "Download EP"
        else -> "Download Album"
    }
}

fun isPlaceholderArtists(artists: List<ArtistRef>): Boolean =
    artists.isEmpty() || (
        artists.size == 1 &&
            artists[0].id.isNullOrBlank() &&
            (artists[0].name.isBlank() || artists[0].name.equals("Artist", ignoreCase = true) || artists[0].name.equals("Unknown Artist", ignoreCase = true))
        )

fun compactReleaseDuration(raw: String?): String? {
    val src = raw?.trim().orEmpty()
    if (src.isEmpty()) return null
    val h = Regex("""(\d+)\s*hours?""", RegexOption.IGNORE_CASE).find(src)?.groupValues?.getOrNull(1)?.toIntOrNull()
    val m = Regex("""(\d+)\s*minutes?""", RegexOption.IGNORE_CASE).find(src)?.groupValues?.getOrNull(1)?.toIntOrNull()
    val s = Regex("""(\d+)\s*seconds?""", RegexOption.IGNORE_CASE).find(src)?.groupValues?.getOrNull(1)?.toIntOrNull()
    if (h != null || m != null || s != null) {
        return buildList {
            if (h != null && h > 0) add("${h}h")
            if (m != null && m > 0) add("${m}m")
            if ((h == null || h == 0) && s != null && s > 0) add("${s}s")
        }.joinToString(" ").ifBlank { null }
    }
    return src.takeIf { it.matches(Regex("""\d+:\d+(?::\d+)?""")) }
}

@Serializable
data class ArtistDetailData(
    val channelId: String = "",
    val name: String = "",
    val description: String? = null,
    val subscribers: String? = null,
    val views: String? = null,
    val subscribed: Boolean = false,
    val thumbnailUrl: String? = null,
    val shuffleId: String? = null,
    val radioId: String? = null,
    val topSongs: List<TrackItem> = emptyList(),
    val songsBrowseId: String? = null,
    val albums: List<MediaCardItem> = emptyList(),
    val singles: List<MediaCardItem> = emptyList(),
    val videos: List<MediaCardItem> = emptyList(),
    val related: List<MediaCardItem> = emptyList(),
)

@Serializable
data class PlaylistDetailData(
    val id: String = "",
    val title: String = "",
    val description: String? = null,
    val author: String? = null,
    val year: String? = null,
    val duration: String? = null,
    val trackCount: Int = 0,
    val privacy: String? = "On Device",
    val owned: Boolean = false,
    val thumbnailUrl: String? = null,
    val tracks: List<TrackItem> = emptyList(),
    val related: List<MediaCardItem> = emptyList(),
)

@Serializable
data class PodcastEpisodeItem(
    val videoId: String = "",
    val title: String = "",
    val description: String? = null,
    val date: String? = null,
    val duration: String? = null,
    val durationSeconds: Long? = null,
    val thumbnailUrl: String? = null,
    val podcastId: String? = null,
    val podcastTitle: String? = null,
    val playedSeconds: Long = 0L,
)

@Serializable
data class PodcastDetailData(
    val id: String = "",
    val title: String = "",
    val author: String? = null,
    val description: String? = null,
    val thumbnailUrl: String? = null,
    val episodes: List<PodcastEpisodeItem> = emptyList(),
)

@Serializable
data class LyricLine(
    val text: String = "",
    val startTimeMs: Long? = null,
    val endTimeMs: Long? = null,
)

@Serializable
data class LyricsData(
    val synced: Boolean = false,
    val source: String? = null,
    val lines: List<LyricLine> = emptyList(),
    val rawLyrics: String? = null,
) {
    fun activeLineIndex(positionMs: Long): Int {
        if (!synced || lines.isEmpty()) return -1
        var idx = -1
        for (i in lines.indices) {
            val start = lines[i].startTimeMs ?: continue
            if (start <= positionMs) idx = i else break
        }
        return idx
    }

    fun effectiveLineIndex(positionMs: Long, durationMs: Long): Int {
        if (lines.isEmpty()) return -1
        if (synced) return activeLineIndex(positionMs)
        if (durationMs <= 0L) return 0
        val progress = (positionMs.toFloat() / durationMs.toFloat()).coerceIn(0f, 0.99f)
        return (progress * lines.size).toInt().coerceIn(0, lines.lastIndex)
    }
}

@Serializable
data class ResolvedStreamInfo(
    val videoId: String,
    val url: String,
    val mimeType: String = "audio/mp4",
    val bitrateKbps: Int = 128,
    val durationMs: Long = 0L,
    val contentLength: Long = 0L,
    val userAgent: String = "",
    val clientName: String = "",
)

fun formatDurationMs(ms: Long): String {
    if (ms <= 0L) return "0:00"
    val totalSecs = ms / 1000L
    val hours = totalSecs / 3600L
    val mins = (totalSecs % 3600L) / 60L
    val secs = totalSecs % 60L
    return if (hours > 0L) "%d:%02d:%02d".format(hours, mins, secs) else "%d:%02d".format(mins, secs)
}
