package com.resona.music

import com.resona.music.data.extractVisitorDataFromSwJs
import com.resona.music.data.migrateLegacyProfile
import com.resona.music.data.sortIpv6First
import kotlinx.serialization.json.Json
import java.net.InetAddress
import com.resona.music.model.AlbumDetailData
import com.resona.music.model.AppConfig
import com.resona.music.model.ArtistRef
import com.resona.music.model.BackdropStyle
import com.resona.music.model.LocalPlaylist
import com.resona.music.model.LocalProfile
import com.resona.music.model.LyricLine
import com.resona.music.model.LyricsData
import com.resona.music.model.MediaCardItem
import com.resona.music.model.RepeatMode
import com.resona.music.model.TrackItem
import com.resona.music.model.formatDurationMs
import com.resona.music.model.canonicalTrackKey
import com.resona.music.model.compactReleaseDuration
import com.resona.music.model.isCleanEditTitle
import com.resona.music.model.isPlaceholderArtists
import com.resona.music.model.isSafeHttpsUrl
import com.resona.music.model.isSingleReleaseCard
import com.resona.music.model.isValidVideoId
import com.resona.music.model.stripPlayStatsText
import com.resona.music.player.isAllowedUpdateUrl
import com.resona.music.player.isNewerSemver
import com.resona.music.ui.theme.ResonaWaveMint
import com.resona.music.viewmodel.resolveBestArtistChannelId
import com.resona.music.ui.theme.buildGlassPalette
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ResonaModelsAndThemeTest {
    @Test
    fun trackArtistLineAndMusicPriority() {
        val unknown = TrackItem(videoId = "v1", title = "Test")
        assertEquals("Unknown Artist", unknown.artistLine())
        assertTrue(unknown.isOfficialMusic)

        val multi = TrackItem(
            videoId = "v2",
            title = "BbY WOW",
            artists = listOf(ArtistRef("KAROL G"), ArtistRef("Judeline")),
            resultType = "video",
        )
        assertEquals("KAROL G, Judeline", multi.artistLine())
        assertFalse(multi.isOfficialMusic)
    }

    @Test
    fun syncedLyricsActiveIndexTracksTimestampSmoothly() {
        val lyrics = LyricsData(
            synced = true,
            lines = listOf(
                LyricLine("Line 1", startTimeMs = 5_000L, endTimeMs = 10_000L),
                LyricLine("Line 2", startTimeMs = 14_000L, endTimeMs = 19_000L),
                LyricLine("Line 3", startTimeMs = 22_000L, endTimeMs = 28_000L),
            ),
        )
        assertEquals(-1, lyrics.activeLineIndex(2_000L))
        assertEquals(0, lyrics.activeLineIndex(5_000L))
        // Keeps previous line anchored during inter-line gap (12s) rather than jumping to 0
        assertEquals(0, lyrics.activeLineIndex(12_000L))
        assertEquals(1, lyrics.activeLineIndex(16_500L))
        assertEquals(2, lyrics.activeLineIndex(30_000L))
    }

    @Test
    fun localPlaylistConvertsToCardAndDetailCleanly() {
        val track = TrackItem(videoId = "abc", title = "Track One", thumbnailUrl = "https://example.com/1.jpg")
        val pl = LocalPlaylist(id = "pl1", title = "Late Night", description = "Chill", tracks = listOf(track))
        assertEquals("1 song · Chill", pl.toCard().subtitle)
        assertEquals(1, pl.toDetail().trackCount)
        assertTrue(pl.toDetail().owned)
    }

    @Test
    fun repeatModeAndDurationFormatting() {
        assertEquals(RepeatMode.ALL, RepeatMode.OFF.cycle())
        assertEquals(RepeatMode.ONE, RepeatMode.ALL.cycle())
        assertEquals(RepeatMode.OFF, RepeatMode.ONE.cycle())
        assertEquals("3:46", formatDurationMs(226_000L))
        assertEquals("1:02:05", formatDurationMs(3_725_000L))
    }

    @Test
    fun glassPaletteDiffersCleanlyBetweenDarkAndLight() {
        val dark = buildGlassPalette(isDark = true, accent = ResonaWaveMint, backdrop = BackdropStyle.FROSTED_GLASS)
        val light = buildGlassPalette(isDark = false, accent = ResonaWaveMint, backdrop = BackdropStyle.FROSTED_GLASS)
        assertTrue(dark.isDark)
        assertFalse(light.isDark)
        assertTrue(dark.textPrimary != light.textPrimary)
    }

    @Test
    fun legacyListenerProfileAndHandleMigrateCleanly() {
        val legacy = AppConfig(profile = LocalProfile(displayName = "Listener", handle = "@resona.local"))
        val migrated = migrateLegacyProfile(legacy)
        assertEquals("My Profile", migrated.profile.displayName)
        assertEquals("", migrated.profile.handle)

        val custom = AppConfig(profile = LocalProfile(displayName = "Arnab", handle = "@old"))
        val migratedCustom = migrateLegacyProfile(custom)
        assertEquals("Arnab", migratedCustom.profile.displayName)
        assertEquals("", migratedCustom.profile.handle)
    }

    @Test
    fun sortIpv6FirstAndSwJsVisitorDataExtractionWork() {
        val v4 = InetAddress.getByName("117.99.238.185")
        val v6 = InetAddress.getByName("2401:4900:3e34::1")
        val sorted = sortIpv6First(listOf(v4, v6))
        assertEquals(v6, sorted[0])
        assertEquals(v4, sorted[1])

        val sample = ")]}'\n[[null,null,[[[\"a\",\"b\",\"c\",\"d\",\"e\",\"f\",\"g\",\"h\",\"i\",\"j\",\"k\",\"l\",\"m\",\"CgtTestVisitor123\"]]]]]"
        val extracted = extractVisitorDataFromSwJs(sample, Json { ignoreUnknownKeys = true })
        assertEquals("CgtTestVisitor123", extracted)
        assertEquals(null, extractVisitorDataFromSwJs("invalid json", Json))
    }

    @Test
    fun statsScrubbingAndSecurityValidatorsWork() {
        assertEquals("Sohail Sen", stripPlayStatsText("Sohail Sen · 92.5M monthly audience"))
        assertEquals("Vishal Dadlani", stripPlayStatsText("Vishal Dadlani • 109K subscribers"))
        assertEquals("", stripPlayStatsText("113M monthly audience"))
        assertTrue(isValidVideoId("XPDec1vxj6s"))
        assertFalse(isValidVideoId("../secret"))
        assertFalse(isValidVideoId("a/b"))
        assertTrue(isSafeHttpsUrl("https://rr1.googlevideo.com/videoplayback?id=1"))
        assertFalse(isSafeHttpsUrl("http://insecure.example.com/audio.m4a"))
        assertFalse(isSafeHttpsUrl("file:///etc/passwd"))
        assertFalse(isSafeHttpsUrl("https://ok.com\r\nInjected: bad"))
    }

    @Test
    fun explicitCanonicalKeyAndUpdaterValidatorsWork() {
        val art = listOf(ArtistRef(name = "Artist X"))
        assertEquals(
            canonicalTrackKey("Song XYZ (Explicit)", art),
            canonicalTrackKey("Song XYZ (Official Video)", art),
        )
        assertTrue(isCleanEditTitle("Song XYZ (Clean)"))
        assertFalse(isCleanEditTitle("Song XYZ (Official Audio)"))

        assertTrue(isNewerSemver("v1.2.0", "1.1.9"))
        assertFalse(isNewerSemver("v1.0.0", "1.0.0"))
        assertFalse(isNewerSemver("v0.9.5", "1.0.0"))
        assertTrue(isAllowedUpdateUrl("https://github.com/ALPHAX28/Resona/releases/download/v1.0.1/Resona-v1.0.1-release.apk"))
        assertFalse(isAllowedUpdateUrl("https://evil.example.com/Resona.apk"))
        assertFalse(isAllowedUpdateUrl("http://github.com/Resona.apk"))
    }

    @Test
    fun resolveBestArtistChannelIdPrefersExactMatch() {
        val candidates = listOf(
            MediaCardItem(kind = "artist", title = "Ed Sheeran Tribute", browseId = "UCtribute"),
            MediaCardItem(kind = "artist", title = "Ed Sheeran", browseId = ""),
            MediaCardItem(kind = "artist", title = "ed sheeran", browseId = "UClmXPfaYhXOYsNn_QUyheWQ"),
        )
        assertEquals("UClmXPfaYhXOYsNn_QUyheWQ", resolveBestArtistChannelId("Ed Sheeran", candidates))
        assertEquals("UCtribute", resolveBestArtistChannelId("Unknown Name", candidates))
        assertEquals(null, resolveBestArtistChannelId("Ed Sheeran", listOf(MediaCardItem(kind = "artist", title = "Ed Sheeran", browseId = null))))
    }

    @Test
    fun albumReleaseTypeDurationAndPlaceholderArtistHelpersWork() {
        assertTrue(isPlaceholderArtists(emptyList()))
        assertTrue(isPlaceholderArtists(listOf(ArtistRef(name = "Artist"))))
        assertFalse(isPlaceholderArtists(listOf(ArtistRef(name = "Arijit Singh", id = "UC123"))))

        assertEquals("4m 38s", compactReleaseDuration("4 minutes, 38 seconds"))
        assertEquals("1h 12m", compactReleaseDuration("1 hour, 12 minutes, 4 seconds"))
        assertEquals("34:32", compactReleaseDuration("34:32"))
        assertEquals(null, compactReleaseDuration(""))

        val single = AlbumDetailData(title = "Mangal Rang", subtitle = "Single · 2026", trackCount = 1, tracks = listOf(TrackItem(videoId = "v1", title = "Mangal Rang")))
        assertEquals("Single", single.releaseTypeLabel())
        assertTrue(single.isSingleTrack())
        assertEquals("Download", single.downloadButtonLabel())

        val ep = AlbumDetailData(title = "Mini EP", albumType = "EP", trackCount = 4)
        assertEquals("EP", ep.releaseTypeLabel())
        assertFalse(ep.isSingleTrack())
        assertEquals("Download EP", ep.downloadButtonLabel())

        val album = AlbumDetailData(title = "Full Album", trackCount = 12)
        assertEquals("Album", album.releaseTypeLabel())
        assertEquals("Download Album", album.downloadButtonLabel())

        assertTrue(isSingleReleaseCard(MediaCardItem(kind = "album", browseId = "MPREb_1", subtitle = "Single · 2026")))
        assertFalse(isSingleReleaseCard(MediaCardItem(kind = "album", browseId = "MPREb_2", subtitle = "EP · 2026")))
        assertFalse(isSingleReleaseCard(MediaCardItem(kind = "album", browseId = "MPREb_3", subtitle = "Album · 2026")))
        assertFalse(isSingleReleaseCard(MediaCardItem(kind = "song", subtitle = "Single · 2026")))
    }
}
