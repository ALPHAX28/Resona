package com.resona.music

import com.resona.music.data.migrateLegacyProfile
import com.resona.music.model.AlbumRef
import com.resona.music.model.AppConfig
import com.resona.music.model.AppThemeMode
import com.resona.music.model.ArtistRef
import com.resona.music.model.AudioQualityPref
import com.resona.music.model.BackdropStyle
import com.resona.music.model.LocalPlaylist
import com.resona.music.model.LocalProfile
import com.resona.music.model.TrackItem
import com.resona.music.model.decodeBackupIntoAppConfig
import com.resona.music.model.encodeUnifiedBackupV2
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class UnifiedBackupTest {
    @Test
    fun unifiedV2RoundTripPreservesSharedAndAndroidFields() {
        val track = TrackItem(
            videoId = "v_101",
            title = "Kesariya",
            artists = listOf(ArtistRef("Arijit Singh", "UC_ARIJIT_123456789012")),
            album = AlbumRef("Brahmastra", "MPREb_101"),
            duration = "4:28",
            durationSeconds = 268L,
            thumbnailUrl = "https://example.com/k.jpg",
            likeStatus = "LIKE",
        )
        val original = AppConfig(
            themeMode = AppThemeMode.SYSTEM,
            backdrop = BackdropStyle.OBSIDIAN_OLED,
            dynamicAlbumAccent = false,
            prefetchNextTrack = true,
            autoplayRadio = false,
            persistentSlowRetry = true,
            allowExplicit = false,
            audioQuality = AudioQualityPref.BALANCED,
            countryCode = "IN",
            cacheLimitMb = 2048,
            profile = LocalProfile(displayName = "Arnab", handle = "", bio = "Test bio"),
            recentSearches = listOf("kesariya"),
            likedTracks = listOf(track),
            recentlyPlayed = listOf(track),
            localPlaylists = listOf(
                LocalPlaylist(
                    id = "pl_1",
                    title = "Favorites",
                    tracks = listOf(track),
                    updatedAt = 1_750_000_000_000L,
                ),
            ),
            episodeProgressSeconds = mapOf("ep_9" to 95L),
            trackListenCounts = mapOf("v_101" to 4),
            engagedArtists = mapOf("UC_ARIJIT_123456789012" to 6),
            skippedTrackIds = listOf("skip_9"),
        )

        val raw = encodeUnifiedBackupV2(original)
        val root = Json.parseToJsonElement(raw).jsonObject
        assertEquals("resona-backup", root["format"]?.jsonPrimitive?.content)
        assertEquals(2, root["version"]?.jsonPrimitive?.int)
        assertEquals("android", root["source_platform"]?.jsonPrimitive?.content)
        assertEquals("system", root["settings"]?.jsonObject?.get("theme_mode")?.jsonPrimitive?.content)
        assertEquals("balanced", root["settings"]?.jsonObject?.get("audio_quality")?.jsonPrimitive?.content)
        assertEquals(
            6f,
            root["taste"]?.jsonObject?.get("artist_scores")?.jsonObject?.get("arijit singh")?.jsonPrimitive?.content?.toFloat(),
        )

        val restored = decodeBackupIntoAppConfig(raw, AppConfig())
        assertEquals(original.themeMode, restored.themeMode)
        assertEquals(original.backdrop, restored.backdrop)
        assertEquals(original.dynamicAlbumAccent, restored.dynamicAlbumAccent)
        assertEquals(original.autoplayRadio, restored.autoplayRadio)
        assertEquals(original.allowExplicit, restored.allowExplicit)
        assertEquals(original.audioQuality, restored.audioQuality)
        assertEquals(original.cacheLimitMb, restored.cacheLimitMb)
        assertEquals("Arnab", restored.profile.displayName)
        assertEquals(original.likedTracks, restored.likedTracks)
        assertEquals(original.localPlaylists, restored.localPlaylists)
        assertEquals(original.episodeProgressSeconds, restored.episodeProgressSeconds)
        assertEquals(original.trackListenCounts, restored.trackListenCounts)
        assertEquals(original.engagedArtists, restored.engagedArtists)
        assertEquals(original.skippedTrackIds, restored.skippedTrackIds)
    }

    @Test
    fun androidImportsDesktopV2AndPreservesAndroidOnlyFields() {
        val current = AppConfig(
            backdrop = BackdropStyle.AMBIENT_GLOW,
            cacheLimitMb = 4096,
            profile = LocalProfile(displayName = "Arnab", handle = "", bio = "Keep me"),
            episodeProgressSeconds = mapOf("ep_keep" to 42L),
            trackListenCounts = mapOf("existing" to 2),
        )
        val desktopV2 = """
            {
              "format": "resona-backup",
              "version": 2,
              "exported_at_epoch": 1798600000,
              "source_platform": "desktop",
              "library": {
                "recent_searches": ["daft punk"],
                "liked_tracks": [{
                  "video_id": "d_1",
                  "title": "Veridis Quo",
                  "artists": [{ "name": "Daft Punk", "id": null }],
                  "duration_seconds": 345,
                  "is_explicit": false,
                  "result_type": "song"
                }],
                "recently_played": [],
                "local_playlists": [{
                  "id": "desk_pl_1",
                  "title": "Night Drive",
                  "tracks": [],
                  "updated_at": 1700000000000
                }],
                "saved_albums": [],
                "followed_artists": [],
                "saved_podcasts": []
              },
              "settings": {
                "theme_mode": "light",
                "dynamic_album_accent": true,
                "prefetch_next_track": false,
                "autoplay_radio": true,
                "audio_quality": "balanced",
                "country_code": "US"
              },
              "taste": {
                "skipped_video_ids": ["d_skip"],
                "track_listen_counts": {},
                "engaged_artists": {},
                "artist_scores": { "daft punk": 8.4 },
                "engaged_seeds": []
              },
              "platform_extras": {
                "desktop": {
                  "backdrop": "MicaAlt",
                  "volume": 0.42,
                  "eq_enabled": true,
                  "eq_preset": "Bass Boost",
                  "eq_bands_db": [6.0, 4.0, 0.0, 1.0, 2.0],
                  "bass_boost": 0.65
                }
              }
            }
        """.trimIndent()

        val imported = migrateLegacyProfile(decodeBackupIntoAppConfig(desktopV2, current))
        assertEquals(AppThemeMode.LIGHT, imported.themeMode)
        assertFalse(imported.prefetchNextTrack)
        assertEquals(AudioQualityPref.BALANCED, imported.audioQuality)
        assertEquals("US", imported.countryCode)
        assertEquals("d_1", imported.likedTracks.first().videoId)
        assertEquals(1_700_000_000_000L, imported.localPlaylists.first().updatedAt)
        assertEquals(8, imported.engagedArtists["daft punk"])
        assertEquals(listOf("d_skip"), imported.skippedTrackIds)
        // Android-only fields preserved
        assertEquals(BackdropStyle.AMBIENT_GLOW, imported.backdrop)
        assertEquals(4096, imported.cacheLimitMb)
        assertEquals("Arnab", imported.profile.displayName)
        assertEquals(mapOf("ep_keep" to 42L), imported.episodeProgressSeconds)
        assertEquals(mapOf("existing" to 2), imported.trackListenCounts)
    }

    @Test
    fun androidImportsLegacyDesktopV1AndLegacyAndroidRawAndRejectsUnknown() {
        val current = AppConfig(profile = LocalProfile(displayName = "My Profile", handle = ""))

        val desktopV1 = """
            {
              "format": "resona-backup",
              "version": 1,
              "exported_at_epoch": 1700000000,
              "config": {
                "dark_mode": false,
                "dynamic_album_accent": true,
                "prefetch_next_track": true,
                "autoplay_radio": true,
                "audio_quality": "BestAvailable",
                "country_code": "GB",
                "recent_played": [{ "video_id": "leg_1", "title": "Old Track" }],
                "local_playlists": [{ "id": "p1", "title": "Old PL", "updated_at": 1700000000, "tracks": [] }]
              }
            }
        """.trimIndent()
        val fromV1 = decodeBackupIntoAppConfig(desktopV1, current)
        assertEquals(AppThemeMode.LIGHT, fromV1.themeMode)
        assertEquals("GB", fromV1.countryCode)
        assertEquals("leg_1", fromV1.recentlyPlayed.first().videoId)
        assertEquals(1_700_000_000_000L, fromV1.localPlaylists.first().updatedAt)

        val androidLegacy = """
            {
              "themeMode": "DARK",
              "countryCode": "CA",
              "profile": { "displayName": "Listener", "handle": "@legacy" },
              "likedTracks": [{ "videoId": "old_a", "title": "Legacy Song" }]
            }
        """.trimIndent()
        val fromLegacyAndroid = migrateLegacyProfile(decodeBackupIntoAppConfig(androidLegacy, current))
        assertEquals("CA", fromLegacyAndroid.countryCode)
        assertEquals("My Profile", fromLegacyAndroid.profile.displayName)
        assertEquals("", fromLegacyAndroid.profile.handle)
        assertEquals("old_a", fromLegacyAndroid.likedTracks.first().videoId)

        val bad = runCatching { decodeBackupIntoAppConfig("""{"foo":"bar"}""", current) }
        assertTrue(bad.isFailure)
    }
}
