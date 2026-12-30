package com.resona.music.data

import android.content.Context
import com.resona.music.model.AppConfig
import com.resona.music.model.LocalPlaylist
import com.resona.music.model.MediaCardItem
import com.resona.music.model.TrackItem
import com.resona.music.model.decodeBackupIntoAppConfig
import com.resona.music.model.encodeUnifiedBackupV2
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import java.io.File
import java.util.UUID

internal fun migrateLegacyProfile(cfg: AppConfig): AppConfig {
    val rawName = cfg.profile.displayName.trim()
    val nextName = if (rawName.equals("Listener", ignoreCase = true) || rawName.isEmpty()) {
        "My Profile"
    } else {
        cfg.profile.displayName
    }
    val nextHandle = ""
    return if (nextName != cfg.profile.displayName || nextHandle != cfg.profile.handle) {
        cfg.copy(profile = cfg.profile.copy(displayName = nextName, handle = nextHandle))
    } else {
        cfg
    }
}

class LocalLibraryRepository(private val context: Context) {
    private val json = Json {
        ignoreUnknownKeys = true
        prettyPrint = true
        encodeDefaults = true
    }

    private val configFile = File(context.filesDir, "resona_config.json")
    private val lock = Any()

    private val _config = MutableStateFlow(loadSync())
    val config: StateFlow<AppConfig> = _config.asStateFlow()

    private fun loadSync(): AppConfig = runCatching {
        if (configFile.isFile) {
            val decoded = json.decodeFromString<AppConfig>(configFile.readText())
            val migrated = migrateLegacyProfile(decoded)
            if (migrated != decoded) {
                runCatching {
                    val tmp = File(context.filesDir, "resona_config.json.tmp")
                    tmp.writeText(json.encodeToString(AppConfig.serializer(), migrated))
                    if (!tmp.renameTo(configFile)) {
                        configFile.writeText(json.encodeToString(AppConfig.serializer(), migrated))
                        tmp.delete()
                    }
                }
            }
            migrated
        } else {
            AppConfig()
        }
    }.getOrElse { AppConfig() }

    private fun saveSync(next: AppConfig) {
        synchronized(lock) {
            _config.value = next
            runCatching {
                val tmp = File(context.filesDir, "resona_config.json.tmp")
                tmp.writeText(json.encodeToString(AppConfig.serializer(), next))
                if (!tmp.renameTo(configFile)) {
                    configFile.writeText(json.encodeToString(AppConfig.serializer(), next))
                    tmp.delete()
                }
            }
        }
    }

    fun updateConfig(transform: (AppConfig) -> AppConfig) {
        synchronized(lock) {
            val updated = transform(_config.value)
            saveSync(updated)
        }
    }

    fun isLiked(videoId: String): Boolean =
        _config.value.likedTracks.any { it.videoId == videoId }

    fun toggleLike(track: TrackItem): Boolean {
        var nowLiked = false
        updateConfig { cfg ->
            val exists = cfg.likedTracks.any { it.videoId == track.videoId }
            val nextLiked = if (exists) {
                nowLiked = false
                cfg.likedTracks.filterNot { it.videoId == track.videoId }
            } else {
                nowLiked = true
                listOf(track.copy(likeStatus = "LIKE")) +
                    cfg.likedTracks.filterNot { it.videoId == track.videoId }
            }
            cfg.copy(likedTracks = nextLiked)
        }
        return nowLiked
    }

    /** Records a track into Recently Played only after >= 5s of active listening, deduped to front, capped at 200. */
    fun recordRecentlyPlayed(track: TrackItem) {
        if (track.videoId.isBlank()) return
        updateConfig { cfg ->
            val deduped = listOf(track) + cfg.recentlyPlayed.filterNot { it.videoId == track.videoId }
            val nextTrackCounts = cfg.trackListenCounts.toMutableMap()
            nextTrackCounts[track.videoId] = (nextTrackCounts[track.videoId] ?: 0) + 1
            val nextArtistScores = cfg.engagedArtists.toMutableMap()
            track.artists.forEach { art ->
                val key = (art.id ?: art.name).trim()
                if (key.isNotEmpty()) {
                    nextArtistScores[key] = (nextArtistScores[key] ?: 0) + 2
                }
            }
            cfg.copy(
                recentlyPlayed = deduped.take(200),
                trackListenCounts = nextTrackCounts,
                engagedArtists = nextArtistScores,
                skippedTrackIds = cfg.skippedTrackIds.filterNot { it == track.videoId },
            )
        }
    }

    fun recordQuickSkip(videoId: String) {
        if (videoId.isBlank()) return
        updateConfig { cfg ->
            val nextSkipped = (listOf(videoId) + cfg.skippedTrackIds.filterNot { it == videoId }).take(80)
            cfg.copy(skippedTrackIds = nextSkipped)
        }
    }

    fun clearRecentlyPlayed() {
        updateConfig { it.copy(recentlyPlayed = emptyList()) }
    }

    fun addRecentSearch(query: String) {
        val clean = query.trim()
        if (clean.isEmpty()) return
        updateConfig { cfg ->
            val next = (listOf(clean) + cfg.recentSearches.filterNot { it.equals(clean, ignoreCase = true) })
                .take(12)
            cfg.copy(recentSearches = next)
        }
    }

    fun removeRecentSearch(query: String) {
        updateConfig { cfg ->
            cfg.copy(recentSearches = cfg.recentSearches.filterNot { it.equals(query, ignoreCase = true) })
        }
    }

    fun clearRecentSearches() {
        updateConfig { it.copy(recentSearches = emptyList()) }
    }

    fun createPlaylist(title: String, description: String? = null, initialTrack: TrackItem? = null): LocalPlaylist {
        val id = "local_pl_${UUID.randomUUID().toString().take(8)}"
        val pl = LocalPlaylist(
            id = id,
            title = title.trim().ifBlank { "Untitled Playlist" },
            description = description?.trim()?.takeIf { it.isNotEmpty() },
            tracks = listOfNotNull(initialTrack),
            thumbnailUrl = initialTrack?.thumbnailUrl,
            updatedAt = System.currentTimeMillis(),
        )
        updateConfig { cfg -> cfg.copy(localPlaylists = listOf(pl) + cfg.localPlaylists) }
        return pl
    }

    fun addTrackToPlaylist(playlistId: String, track: TrackItem): Boolean {
        var added = false
        updateConfig { cfg ->
            val updated = cfg.localPlaylists.map { pl ->
                if (pl.id == playlistId) {
                    if (pl.tracks.none { it.videoId == track.videoId }) {
                        added = true
                        pl.copy(
                            tracks = pl.tracks + track,
                            thumbnailUrl = pl.thumbnailUrl ?: track.thumbnailUrl,
                            updatedAt = System.currentTimeMillis(),
                        )
                    } else {
                        pl
                    }
                } else pl
            }
            cfg.copy(localPlaylists = updated)
        }
        return added
    }

    fun removeTrackFromPlaylist(playlistId: String, videoId: String) {
        updateConfig { cfg ->
            cfg.copy(
                localPlaylists = cfg.localPlaylists.map { pl ->
                    if (pl.id == playlistId) {
                        pl.copy(
                            tracks = pl.tracks.filterNot { it.videoId == videoId },
                            updatedAt = System.currentTimeMillis(),
                        )
                    } else pl
                },
            )
        }
    }

    fun deletePlaylist(playlistId: String) {
        updateConfig { cfg ->
            cfg.copy(localPlaylists = cfg.localPlaylists.filterNot { it.id == playlistId })
        }
    }

    fun toggleSavedAlbum(album: MediaCardItem): Boolean {
        var saved = false
        updateConfig { cfg ->
            val id = album.browseId ?: album.id
            val exists = cfg.savedAlbums.any { (it.browseId ?: it.id) == id }
            val next = if (exists) {
                saved = false
                cfg.savedAlbums.filterNot { (it.browseId ?: it.id) == id }
            } else {
                saved = true
                listOf(album) + cfg.savedAlbums
            }
            cfg.copy(savedAlbums = next)
        }
        return saved
    }

    fun toggleFollowedArtist(artist: MediaCardItem): Boolean {
        var following = false
        updateConfig { cfg ->
            val id = artist.browseId ?: artist.id
            val exists = cfg.followedArtists.any { (it.browseId ?: it.id) == id }
            val next = if (exists) {
                following = false
                cfg.followedArtists.filterNot { (it.browseId ?: it.id) == id }
            } else {
                following = true
                listOf(artist) + cfg.followedArtists
            }
            cfg.copy(followedArtists = next)
        }
        return following
    }

    fun isAlbumSaved(browseId: String): Boolean =
        _config.value.savedAlbums.any { (it.browseId ?: it.id) == browseId }

    fun isArtistFollowed(channelId: String): Boolean =
        _config.value.followedArtists.any { (it.browseId ?: it.id) == channelId }

    fun toggleSavedPodcast(podcast: MediaCardItem): Boolean {
        var saved = false
        updateConfig { cfg ->
            val id = podcast.browseId ?: podcast.id
            val exists = cfg.savedPodcasts.any { (it.browseId ?: it.id) == id }
            val next = if (exists) {
                saved = false
                cfg.savedPodcasts.filterNot { (it.browseId ?: it.id) == id }
            } else {
                saved = true
                listOf(podcast) + cfg.savedPodcasts
            }
            cfg.copy(savedPodcasts = next)
        }
        return saved
    }

    fun isPodcastSaved(podcastId: String): Boolean =
        _config.value.savedPodcasts.any { (it.browseId ?: it.id) == podcastId }

    fun saveEpisodeProgress(videoId: String, positionSeconds: Long) {
        if (videoId.isBlank()) return
        updateConfig { cfg ->
            val next = cfg.episodeProgressSeconds.toMutableMap()
            next[videoId] = positionSeconds.coerceAtLeast(0L)
            cfg.copy(episodeProgressSeconds = next)
        }
    }

    /** Ranks recommendation candidates using engaged artists, likes, listen counts, and skip penalties. */
    fun rankRecommendations(
        candidates: List<TrackItem>,
        existingQueueIds: Set<String>,
        limit: Int = 15,
    ): List<TrackItem> {
        val cfg = _config.value
        val skipped = cfg.skippedTrackIds.toSet()
        val liked = cfg.likedTracks.map { it.videoId }.toSet()
        return candidates
            .asSequence()
            .filter { it.videoId.isNotBlank() && it.videoId !in existingQueueIds }
            .distinctBy { it.videoId }
            .sortedByDescending { track ->
                var score = 0
                if (track.isOfficialMusic) score += 25
                if (track.videoId in liked) score += 40
                if (track.videoId in skipped) score -= 120
                score += (cfg.trackListenCounts[track.videoId] ?: 0) * 6
                track.artists.forEach { a ->
                    val key = (a.id ?: a.name).trim()
                    score += (cfg.engagedArtists[key] ?: 0) * 8
                }
                score
            }
            .take(limit)
            .toList()
    }

    fun exportBackupJson(): String = encodeUnifiedBackupV2(_config.value)

    suspend fun importBackupJson(raw: String): Result<AppConfig> = withContext(Dispatchers.IO) {
        runCatching {
            val parsed = migrateLegacyProfile(decodeBackupIntoAppConfig(raw, _config.value))
            saveSync(parsed)
            parsed
        }
    }
}
