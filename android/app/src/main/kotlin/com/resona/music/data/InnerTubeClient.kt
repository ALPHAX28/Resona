package com.resona.music.data

import android.content.Context
import com.resona.music.model.AlbumDetailData
import com.resona.music.model.AlbumRef
import com.resona.music.model.ArtistDetailData
import com.resona.music.model.ArtistRef
import com.resona.music.model.CatalogShelf
import com.resona.music.model.ExploreData
import com.resona.music.model.LyricLine
import com.resona.music.model.LyricsData
import com.resona.music.model.MediaCardItem
import com.resona.music.model.MoodCategoryGroup
import com.resona.music.model.MoodItem
import com.resona.music.model.PlaylistDetailData
import com.resona.music.model.PodcastDetailData
import com.resona.music.model.PodcastEpisodeItem
import com.resona.music.model.ResolvedStreamInfo
import com.resona.music.model.SearchFilter
import com.resona.music.model.SearchResponseData
import com.resona.music.model.TrackItem
import com.resona.music.model.canonicalTrackKey
import com.resona.music.model.compactReleaseDuration
import com.resona.music.model.isCleanEditTitle
import com.resona.music.model.isPlaceholderArtists
import com.resona.music.model.isSafeHttpsUrl
import com.resona.music.model.stripPlayStatsText
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.async
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.JsonArray
import kotlinx.serialization.json.JsonElement
import kotlinx.serialization.json.JsonObject
import kotlinx.serialization.json.JsonObjectBuilder
import kotlinx.serialization.json.JsonPrimitive
import kotlinx.serialization.json.buildJsonObject
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.intOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import kotlinx.serialization.json.longOrNull
import kotlinx.serialization.json.put
import okhttp3.Cache
import okhttp3.ConnectionPool
import okhttp3.Dns
import okhttp3.HttpUrl
import okhttp3.MediaType.Companion.toMediaType
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.RequestBody.Companion.toRequestBody
import java.io.File
import java.io.IOException
import java.net.Inet6Address
import java.net.InetAddress
import java.util.concurrent.TimeUnit

internal fun sortIpv6First(addresses: List<InetAddress>): List<InetAddress> =
    addresses.sortedBy { if (it is Inet6Address) 0 else 1 }

internal fun extractVisitorDataFromSwJs(rawBody: String, json: Json): String? = runCatching {
    val cleaned = rawBody.trimStart().removePrefix(")]}'")
    val root = json.parseToJsonElement(cleaned).jsonArray
    root.getOrNull(0)?.jsonArray
        ?.getOrNull(2)?.jsonArray
        ?.getOrNull(0)?.jsonArray
        ?.getOrNull(0)?.jsonArray
        ?.getOrNull(13)?.jsonPrimitive?.contentOrNull
        ?.takeIf { it.isNotBlank() }
}.getOrNull()

data class WatchNextResult(
    val upNext: List<TrackItem>,
    val lyrics: LyricsData?,
)

class InnerTubeClient(context: Context) {
    private val json = Json { ignoreUnknownKeys = true }
    private val jsonMedia = "application/json; charset=utf-8".toMediaType()

    val okHttp: OkHttpClient = OkHttpClient.Builder()
        .dns(object : Dns {
            override fun lookup(hostname: String): List<InetAddress> =
                sortIpv6First(Dns.SYSTEM.lookup(hostname))
        })
        .connectionPool(ConnectionPool(8, 2, TimeUnit.MINUTES))
        .connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(15, TimeUnit.SECONDS)
        .cache(Cache(File(context.cacheDir, "resona_http_cache"), 24L * 1024L * 1024L))
        .build()

    // --- InnerTube Client Configs ---
    private fun webRemixBody(extra: JsonObjectBuilder.() -> Unit = {}): String = buildJsonObject {
        put("context", buildJsonObject {
            put("client", buildJsonObject {
                put("clientName", "WEB_REMIX")
                put("clientVersion", "1.20250602.03.00")
                put("hl", "en")
                put("gl", "IN")
            })
        })
        extra()
    }.toString()

    private fun webSearchBody(query: String): String = buildJsonObject {
        put("context", buildJsonObject {
            put("client", buildJsonObject {
                put("clientName", "WEB")
                put("clientVersion", "2.20250602.01.00")
                put("hl", "en")
                put("gl", "IN")
            })
        })
        put("query", query)
    }.toString()

    private fun playerBody(videoId: String, clientName: String, clientVersion: String, osVersion: String? = null): String =
        buildJsonObject {
            put("context", buildJsonObject {
                put("client", buildJsonObject {
                    put("clientName", clientName)
                    put("clientVersion", clientVersion)
                    if (osVersion != null) put("osVersion", osVersion)
                    put("hl", "en")
                    put("gl", "IN")
                })
            })
            put("videoId", videoId)
            put("contentCheckOk", true)
            put("racyCheckOk", true)
        }.toString()

    private suspend fun postMusicJson(endpoint: String, body: String, retries: Int = 2): JsonObject? =
        withContext(Dispatchers.IO) {
            var attempt = 0
            var waitMs = 450L
            while (attempt <= retries) {
                try {
                    val req = Request.Builder()
                        .url("https://music.youtube.com/youtubei/v1/$endpoint?prettyPrint=false")
                        .header("Content-Type", "application/json")
                        .header("Origin", "https://music.youtube.com")
                        .header("Referer", "https://music.youtube.com/")
                        .header("User-Agent", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/135.0.0.0 Safari/537.36")
                        .post(body.toRequestBody(jsonMedia))
                        .build()
                    okHttp.newCall(req).execute().use { resp ->
                        if (resp.isSuccessful) {
                            val raw = resp.body?.string().orEmpty()
                            if (raw.isNotBlank()) return@withContext json.parseToJsonElement(raw).jsonObject
                        }
                    }
                } catch (_: IOException) {
                } catch (_: Exception) {
                }
                attempt++
                if (attempt <= retries) {
                    delay(waitMs)
                    waitMs = (waitMs * 2).coerceAtMost(4000L)
                }
            }
            null
        }

    private suspend fun postAndroidMusicJson(endpoint: String, body: String): JsonObject? =
        withContext(Dispatchers.IO) {
            runCatching {
                val req = Request.Builder()
                    .url("https://music.youtube.com/youtubei/v1/$endpoint?prettyPrint=false")
                    .header("Content-Type", "application/json")
                    .header("User-Agent", "com.google.android.apps.youtube.music/7.29.52 (Linux; U; Android 14) gzip")
                    .post(body.toRequestBody(jsonMedia))
                    .build()
                okHttp.newCall(req).execute().use { resp ->
                    if (!resp.isSuccessful) return@runCatching null
                    val raw = resp.body?.string().orEmpty()
                    if (raw.isBlank()) null else json.parseToJsonElement(raw).jsonObject
                }
            }.getOrNull()
        }

    private suspend fun postYoutubeJson(endpoint: String, body: String, userAgent: String): JsonObject? =
        withContext(Dispatchers.IO) {
            runCatching {
                val req = Request.Builder()
                    .url("https://www.youtube.com/youtubei/v1/$endpoint?prettyPrint=false")
                    .header("Content-Type", "application/json")
                    .header("User-Agent", userAgent)
                    .post(body.toRequestBody(jsonMedia))
                    .build()
                okHttp.newCall(req).execute().use { resp ->
                    if (!resp.isSuccessful) return@runCatching null
                    val raw = resp.body?.string().orEmpty()
                    if (raw.isBlank()) null else json.parseToJsonElement(raw).jsonObject
                }
            }.getOrNull()
        }

    @Volatile
    private var cachedMoodParamsByTitle: Map<String, String> = emptyMap()

    suspend fun fetchHome(countryCode: String = "IN"): List<CatalogShelf> = coroutineScope {
        val body = buildJsonObject {
            put("context", buildJsonObject {
                put("client", buildJsonObject {
                    put("clientName", "WEB_REMIX")
                    put("clientVersion", "1.20250602.03.00")
                    put("hl", "en")
                    put("gl", countryCode)
                })
            })
            put("browseId", "FEmusic_home")
        }.toString()
        val homeDef = async { postMusicJson("browse", body, retries = 3) }
        val exploreDef = async {
            postMusicJson("browse", buildJsonObject {
                put("context", buildJsonObject {
                    put("client", buildJsonObject {
                        put("clientName", "WEB_REMIX")
                        put("clientVersion", "1.20250602.03.00")
                        put("hl", "en")
                        put("gl", countryCode)
                    })
                })
                put("browseId", "FEmusic_explore")
            }.toString(), retries = 1)
        }

        val shelves = mutableListOf<CatalogShelf>()
        val homeRoot = homeDef.await()
        if (homeRoot != null) {
            shelves += parseShelvesFromBrowse(homeRoot)
            // Pull up to 2 continuation pages for richer curated shelves (Trending, New albums & singles, Cozy Season, etc.)
            var nextToken = findFirstContinuationToken(homeRoot)
            var hops = 0
            while (nextToken != null && hops < 3 && shelves.size < 16) {
                hops++
                val contRoot = postMusicJson(
                    "browse",
                    buildJsonObject {
                        put("context", buildJsonObject {
                            put("client", buildJsonObject {
                                put("clientName", "WEB_REMIX")
                                put("clientVersion", "1.20250602.03.00")
                                put("hl", "en")
                                put("gl", countryCode)
                            })
                        })
                        put("continuation", nextToken)
                    }.toString(),
                    retries = 1,
                )
                if (contRoot == null) break
                parseShelvesFromBrowse(contRoot).forEach { shelf ->
                    if (shelves.none { it.title.equals(shelf.title, ignoreCase = true) }) {
                        shelves += shelf
                    }
                }
                nextToken = findFirstContinuationToken(contRoot)
            }
        }

        // Augment with Explore shelves (New releases, charts, curated playlists) so Home stays rich and varied
        val exploreRoot = exploreDef.await()
        if (exploreRoot != null && shelves.size < 16) {
            parseShelvesFromBrowse(exploreRoot).forEach { shelf ->
                val isDup = shelves.any { it.title.equals(shelf.title, ignoreCase = true) }
                if (!isDup && !shelf.title.contains("video", ignoreCase = true)) {
                    shelves += shelf
                }
            }
        }
        // Guarantee a rich, varied editorial Home feed even when unauthenticated YTM returns few shelves
        if (shelves.size < 11) {
            val existingTitles = shelves.map { it.title.lowercase() }.toSet()
            val curatedQueries = listOf(
                Triple("Cozy Acoustic", "acoustic unplugged playlist", SearchFilter.PLAYLISTS),
                Triple("Bollywood Essentials", "top bollywood hits", SearchFilter.ALBUMS),
                Triple("Late Night Chill", "late night lofi chill", SearchFilter.PLAYLISTS),
                Triple("Workout Energy", "workout gym hits", SearchFilter.PLAYLISTS),
                Triple("Throwback Classics", "90s 2000s retro hits", SearchFilter.ALBUMS),
                Triple("Popular Artists", "top indian music artists", SearchFilter.ARTISTS),
            ).filter { (title, _, _) -> title.lowercase() !in existingTitles }

            val extraDefs = curatedQueries.map { (title, query, filter) ->
                async {
                    runCatching {
                        val res = search(query, filter)
                        val cards = when (filter) {
                            SearchFilter.ALBUMS -> res.albums
                            SearchFilter.ARTISTS -> res.artists
                            else -> res.playlists
                        }.take(10)
                        if (cards.size >= 3) CatalogShelf(title = title, items = cards) else null
                    }.getOrNull()
                }
            }
            extraDefs.forEach { def ->
                def.await()?.let { extra ->
                    if (shelves.none { it.title.equals(extra.title, ignoreCase = true) }) {
                        shelves += extra
                    }
                }
            }
        }
        shelves.distinctBy { it.title.lowercase() }
    }

    suspend fun fetchExplore(countryCode: String = "IN"): ExploreData = coroutineScope {
        val exploreDef = async {
            postMusicJson("browse", webRemixBody { put("browseId", "FEmusic_explore") }, retries = 2)
        }
        val chartsDef = async {
            postMusicJson("browse", buildJsonObject {
                put("context", buildJsonObject {
                    put("client", buildJsonObject {
                        put("clientName", "WEB_REMIX")
                        put("clientVersion", "1.20250602.03.00")
                        put("hl", "en")
                        put("gl", countryCode)
                    })
                })
                put("browseId", "FEmusic_charts")
                put("formData", buildJsonObject {
                    put("selectedValues", JsonArray(listOf(JsonPrimitive(countryCode))))
                })
            }.toString(), retries = 2)
        }
        val moodsDef = async {
            postMusicJson("browse", webRemixBody { put("browseId", "FEmusic_moods_and_genres") }, retries = 2)
        }

        val exploreShelves = exploreDef.await()?.let(::parseShelvesFromBrowse).orEmpty()
        val chartsShelves = chartsDef.await()?.let(::parseShelvesFromBrowse).orEmpty()
        val moodGroups = moodsDef.await()?.let(::parseMoodGroups).orEmpty()
            .ifEmpty { defaultMoodGroupsFallback() }

        val chartSongs = chartsShelves.flatMap { it.tracks }.ifEmpty {
            exploreShelves.flatMap { it.tracks }
        }.distinctBy { it.videoId }.take(25)

        val chartArtists = chartsShelves.flatMap { it.items }
            .filter { it.kind == "artist" }
            .distinctBy { it.browseId ?: it.id }
            .take(16)

        val chartVideos = chartsShelves.flatMap { it.items }
            .filter { it.kind != "artist" }
            .distinctBy { it.videoId ?: it.browseId ?: it.id }
            .take(16)

        ExploreData(
            country = countryCode,
            chartSongs = chartSongs,
            chartVideos = chartVideos,
            chartArtists = chartArtists,
            trending = chartSongs.take(15),
            moodGroups = moodGroups,
        )
    }

    suspend fun resolveMoodParams(title: String): String {
        val clean = title.trim().lowercase()
        cachedMoodParamsByTitle[clean]?.let { return it }
        cachedMoodParamsByTitle.entries.firstOrNull { (k, _) -> k.contains(clean) || clean.contains(k) }?.let { return it.value }
        val root = postMusicJson("browse", webRemixBody { put("browseId", "FEmusic_moods_and_genres") }, retries = 1)
        if (root != null) {
            val map = mutableMapOf<String, String>()
            parseMoodGroups(root).forEach { group ->
                group.items.forEach { item ->
                    if (item.title.isNotBlank() && item.params.isNotBlank()) {
                        map[item.title.trim().lowercase()] = item.params
                    }
                }
            }
            if (map.isNotEmpty()) cachedMoodParamsByTitle = map
        }
        return cachedMoodParamsByTitle[clean]
            ?: cachedMoodParamsByTitle.entries.firstOrNull { (k, _) -> k.contains(clean) || clean.contains(k) }?.value
            ?: ""
    }

    suspend fun fetchMoodPlaylists(params: String, titleFallback: String = ""): List<CatalogShelf> = coroutineScope {
        val effectiveParams = params.ifBlank {
            if (titleFallback.isNotBlank()) resolveMoodParams(titleFallback) else ""
        }
        val out = mutableListOf<CatalogShelf>()
        if (effectiveParams.isNotBlank()) {
            val body = webRemixBody {
                put("browseId", "FEmusic_moods_and_genres_category")
                put("params", effectiveParams)
            }
            val root = postMusicJson("browse", body, retries = 2)
            if (root != null) out += parseShelvesFromBrowse(root)
        }
        if (out.isEmpty() && titleFallback.isNotBlank()) {
            val songsDef = async { search("$titleFallback songs", SearchFilter.SONGS) }
            val plDef = async { search("$titleFallback playlist", SearchFilter.PLAYLISTS) }
            val albDef = async { search("$titleFallback music", SearchFilter.ALBUMS) }
            val songs = songsDef.await().tracks
            val playlists = plDef.await().playlists
            val albums = albDef.await().albums
            if (songs.isNotEmpty()) out += CatalogShelf(title = "Top $titleFallback Songs", tracks = songs)
            if (playlists.isNotEmpty()) out += CatalogShelf(title = "Curated Playlists", items = playlists)
            if (albums.isNotEmpty()) out += CatalogShelf(title = "Albums for $titleFallback", items = albums)
        } else if (out.none { it.tracks.isNotEmpty() } && titleFallback.isNotBlank()) {
            val songs = search("$titleFallback songs", SearchFilter.SONGS).tracks
            if (songs.isNotEmpty()) out.add(0, CatalogShelf(title = "Top $titleFallback Songs", tracks = songs))
        }
        out
    }

    suspend fun searchSuggestions(query: String): List<String> {
        val clean = query.trim()
        if (clean.isEmpty()) return emptyList()
        val body = webRemixBody { put("input", clean) }
        val root = postMusicJson("music/get_search_suggestions", body, retries = 0) ?: return emptyList()
        val out = mutableListOf<String>()
        findAllKeys(root, "searchSuggestionRenderer") { obj ->
            val txt = obj["suggestion"]?.let(::runsText)?.trim().orEmpty()
            if (txt.isNotEmpty() && txt !in out) out += txt
        }
        return out.take(8)
    }

    suspend fun search(query: String, filter: SearchFilter = SearchFilter.ALL): SearchResponseData = coroutineScope {
        val clean = query.trim()
        if (clean.isEmpty()) return@coroutineScope SearchResponseData(query = clean)

        val musicDef = async {
            val body = webRemixBody {
                put("query", clean)
                filter.apiParam?.let { p ->
                    val encoded = when (p) {
                        "songs" -> "EgWKAQIIAWoMEAMQBBAJEAoQBRAV"
                        "videos" -> "EgWKAQIQAWoMEAMQBBAJEAoQBRAV"
                        "albums" -> "EgWKAQIYAWoMEAMQBBAJEAoQBRAV"
                        "artists" -> "EgWKAQIgAWoMEAMQBBAJEAoQBRAV"
                        "playlists" -> "EgeKAQQoAEABagwQAxAEEAkQChAFEBV"
                        "podcasts" -> "EgWKAQJQAWoMEAMQBBAJEAoQBRAV"
                        else -> ""
                    }
                    if (encoded.isNotEmpty()) put("params", encoded)
                }
            }
            postMusicJson("search", body, retries = 2)
        }

        val ytFallbackDef = if (filter == SearchFilter.ALL || filter == SearchFilter.VIDEOS) {
            async {
                postYoutubeJson(
                    "search",
                    webSearchBody(clean),
                    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/135.0.0.0 Safari/537.36",
                )
            }
        } else null

        val musicRoot = musicDef.await()
        val tracks = mutableListOf<TrackItem>()
        val albums = mutableListOf<MediaCardItem>()
        val artists = mutableListOf<MediaCardItem>()
        val playlists = mutableListOf<MediaCardItem>()
        val podcasts = mutableListOf<MediaCardItem>()
        val videos = mutableListOf<TrackItem>()
        var topResult: MediaCardItem? = null
        var topTrack: TrackItem? = null

        if (musicRoot != null) {
            findAllKeys(musicRoot, "musicCardShelfRenderer") { obj ->
                val title = obj["title"]?.let(::runsText).orEmpty()
                val rawSub = obj["subtitle"]?.let(::runsText).orEmpty()
                val cleanSub = stripPlayStatsText(rawSub)
                val subArtists = extractArtistsFromRuns(obj["subtitle"])
                val thumb = obj["thumbnail"]?.let(::extractThumbUrl)
                val nav = obj["onTap"]?.jsonObject
                val videoId = nav?.digStr("watchEndpoint", "videoId")
                val browseId = nav?.digStr("browseEndpoint", "browseId")
                if (title.isNotBlank()) {
                    val cardIsExplicit = hasExplicitBadge(obj)
                    val cardType = obj["subtitle"]?.let(::runsText).orEmpty()
                    val isVideoTop = cardType.contains("Video", ignoreCase = true)
                    val candidateCard = MediaCardItem(
                        kind = if (!videoId.isNullOrBlank()) (if (isVideoTop) "video" else "song") else if (browseId?.startsWith("UC") == true) "artist" else "album",
                        id = videoId ?: browseId ?: title,
                        title = title,
                        subtitle = cleanSub,
                        thumbnailUrl = thumb,
                        browseId = browseId,
                        videoId = videoId,
                        isExplicit = cardIsExplicit,
                    )
                    if (topResult == null || (topResult?.kind == "video" && candidateCard.kind != "video")) {
                        topResult = candidateCard
                        if (!videoId.isNullOrBlank()) {
                            topTrack = TrackItem(
                                videoId = videoId,
                                title = title,
                                artists = subArtists.ifEmpty {
                                    listOf(
                                        ArtistRef(
                                            name = cleanSub.substringAfter("·").substringAfter("•")
                                                .substringBefore("·").substringBefore("•").trim().ifBlank { "Artist" },
                                        ),
                                    )
                                },
                                thumbnailUrl = thumb,
                                isExplicit = cardIsExplicit,
                                resultType = if (isVideoTop) "video" else "song",
                            )
                        }
                    }
                }
            }

            findAllKeys(musicRoot, "musicResponsiveListItemRenderer") { obj ->
                parseResponsiveListItem(obj)?.let { parsed ->
                    when (parsed) {
                        is ParsedSearchItem.Track -> {
                            val isVid = parsed.track.resultType.equals("video", ignoreCase = true)
                            if (isVid) {
                                if (videos.none { it.videoId == parsed.track.videoId }) videos += parsed.track
                            } else {
                                if (tracks.none { it.videoId == parsed.track.videoId }) tracks += parsed.track
                            }
                        }
                        is ParsedSearchItem.Card -> when (parsed.card.kind) {
                            "album" -> if (albums.none { it.id == parsed.card.id }) albums += parsed.card
                            "artist" -> if (artists.none { it.id == parsed.card.id }) artists += parsed.card
                            "playlist" -> if (playlists.none { it.id == parsed.card.id }) playlists += parsed.card
                            "podcast" -> if (podcasts.none { it.id == parsed.card.id }) podcasts += parsed.card
                        }
                    }
                }
            }
        }

        // Standard YouTube results placed BELOW YT Music official songs unless music returned empty
        val ytRoot = ytFallbackDef?.await()
        if (ytRoot != null) {
            findAllKeys(ytRoot, "videoRenderer") { obj ->
                val vid = obj["videoId"]?.jsonPrimitive?.contentOrNull ?: return@findAllKeys
                val title = obj["title"]?.let(::runsText).orEmpty()
                val owner = obj["ownerText"]?.let(::runsText).orEmpty()
                val dur = obj["lengthText"]?.let(::runsText)
                val thumb = obj["thumbnail"]?.let(::extractThumbUrl)
                if (title.isNotBlank() && tracks.none { it.videoId == vid } && videos.none { it.videoId == vid }) {
                    videos += TrackItem(
                        videoId = vid,
                        title = title,
                        artists = listOf(ArtistRef(name = owner.ifBlank { "Music Channel" })),
                        duration = dur,
                        durationSeconds = parseDurationText(dur),
                        thumbnailUrl = thumb ?: "https://i.ytimg.com/vi/$vid/hqdefault.jpg",
                        resultType = "video",
                    )
                }
            }
        }

        // Propagate explicit flags across duplicate uploads of the same song and deduplicate strictly
        // (preferring official YT Music songs over video uploads; keeping explicit flag if any copy is marked explicit).
        val explicitKeys = mutableSetOf<String>()
        fun collectExplicit(t: TrackItem) {
            if (t.isExplicit && !isCleanEditTitle(t.title)) {
                explicitKeys += canonicalTrackKey(t.title, t.artists)
            }
        }
        topTrack?.let(::collectExplicit)
        tracks.forEach(::collectExplicit)
        videos.forEach(::collectExplicit)
        if (topResult?.isExplicit == true && !isCleanEditTitle(topResult!!.title)) {
            val topArt = topResult!!.subtitle.substringAfter("·").substringAfter("•").substringBefore("·").substringBefore("•").trim()
            if (topArt.isNotBlank()) {
                explicitKeys += canonicalTrackKey(topResult!!.title, listOf(ArtistRef(topArt)))
            }
        }

        fun applyExplicitFlag(t: TrackItem): TrackItem {
            if (t.isExplicit || isCleanEditTitle(t.title)) return t
            val key = canonicalTrackKey(t.title, t.artists)
            return if (key in explicitKeys) t.copy(isExplicit = true) else t
        }

        val dedupedTracks = mutableListOf<TrackItem>()
        val trackKeyIndex = mutableMapOf<String, Int>()
        tracks.map(::applyExplicitFlag).forEach { candidate ->
            val key = canonicalTrackKey(candidate.title, candidate.artists)
            val existingIdx = trackKeyIndex[key]
            if (existingIdx == null) {
                trackKeyIndex[key] = dedupedTracks.size
                dedupedTracks += candidate
            } else {
                val cur = dedupedTracks[existingIdx]
                val curScore = (if (cur.isExplicit) 4 else 0) + (if (cur.album != null) 2 else 0) + (if (cur.durationSeconds != null) 1 else 0)
                val candScore = (if (candidate.isExplicit) 4 else 0) + (if (candidate.album != null) 2 else 0) + (if (candidate.durationSeconds != null) 1 else 0)
                if (candScore > curScore) {
                    dedupedTracks[existingIdx] = candidate
                } else if (candidate.isExplicit && !cur.isExplicit) {
                    dedupedTracks[existingIdx] = cur.copy(isExplicit = true)
                }
            }
        }

        val dedupedVideos = mutableListOf<TrackItem>()
        val seenVideoKeys = mutableSetOf<String>()
        videos.map(::applyExplicitFlag).forEach { candidate ->
            val key = canonicalTrackKey(candidate.title, candidate.artists)
            if (key !in trackKeyIndex && seenVideoKeys.add(key)) {
                dedupedVideos += candidate
            }
        }

        val normalizedTopTrack = topTrack?.let(::applyExplicitFlag)
        val promotedSongTop = when {
            normalizedTopTrack?.isOfficialMusic == true -> dedupedTracks.firstOrNull {
                canonicalTrackKey(it.title, it.artists) == canonicalTrackKey(normalizedTopTrack.title, normalizedTopTrack.artists)
            } ?: normalizedTopTrack
            dedupedTracks.isNotEmpty() -> dedupedTracks.first()
            else -> null
        }
        val finalTopTrack = promotedSongTop ?: normalizedTopTrack ?: dedupedVideos.firstOrNull()
        val finalTopCard = when {
            promotedSongTop != null && (topResult?.kind == "video" || topResult?.kind == "song") -> MediaCardItem(
                kind = "song",
                id = promotedSongTop.videoId,
                title = promotedSongTop.title,
                subtitle = promotedSongTop.artistLine(),
                thumbnailUrl = promotedSongTop.thumbnailUrl,
                videoId = promotedSongTop.videoId,
                isExplicit = promotedSongTop.isExplicit,
            )
            topResult != null -> {
                val trKey = finalTopTrack?.let { canonicalTrackKey(it.title, it.artists) }
                if (topResult!!.kind == "song" && trKey != null && trKey in explicitKeys && !isCleanEditTitle(topResult!!.title)) {
                    topResult!!.copy(isExplicit = true)
                } else {
                    topResult
                }
            }
            else -> finalTopTrack?.let {
                MediaCardItem(
                    kind = if (it.isOfficialMusic) "song" else "video",
                    id = it.videoId,
                    title = it.title,
                    subtitle = it.artistLine(),
                    thumbnailUrl = it.thumbnailUrl,
                    videoId = it.videoId,
                    isExplicit = it.isExplicit,
                )
            }
        }

        SearchResponseData(
            query = clean,
            filter = filter.apiParam,
            topResult = finalTopCard,
            topTrack = finalTopTrack,
            tracks = dedupedTracks,
            videos = dedupedVideos,
            albums = albums,
            artists = artists,
            playlists = playlists,
            podcasts = podcasts,
        )
    }

    suspend fun fetchAlbum(browseId: String): AlbumDetailData? {
        val root = postMusicJson("browse", webRemixBody { put("browseId", browseId) }, retries = 2) ?: return null
        var title = ""
        var subtitle = ""
        var secondSubtitle = ""
        var desc: String? = null
        var thumb: String? = null
        var headerArtists: List<ArtistRef> = emptyList()
        var audioPlaylistId: String? = null
        findAllKeys(root, "musicResponsiveHeaderRenderer") { obj ->
            if (title.isBlank()) title = obj["title"]?.let(::runsText).orEmpty()
            if (subtitle.isBlank()) subtitle = obj["subtitle"]?.let(::runsText).orEmpty()
            if (secondSubtitle.isBlank()) secondSubtitle = obj["secondSubtitle"]?.let(::runsText).orEmpty()
            if (desc.isNullOrBlank()) desc = obj["description"]?.let(::runsText)?.takeIf { it.isNotBlank() }
            if (thumb.isNullOrBlank()) thumb = obj["thumbnail"]?.let(::extractThumbUrl)
            if (headerArtists.isEmpty()) {
                headerArtists = extractArtistsFromRuns(obj["straplineTextOne"])
                    .ifEmpty { extractArtistsFromRuns(obj["subtitle"]) }
            }
        }
        if (title.isBlank() || headerArtists.isEmpty()) {
            findAllKeys(root, "musicDetailHeaderRenderer") { obj ->
                if (title.isBlank()) title = obj["title"]?.let(::runsText).orEmpty()
                if (subtitle.isBlank()) subtitle = obj["subtitle"]?.let(::runsText).orEmpty()
                if (secondSubtitle.isBlank()) secondSubtitle = obj["secondSubtitle"]?.let(::runsText).orEmpty()
                if (desc.isNullOrBlank()) desc = obj["description"]?.let(::runsText)?.takeIf { it.isNotBlank() }
                if (thumb.isNullOrBlank()) thumb = obj["thumbnail"]?.let(::extractThumbUrl)
                if (headerArtists.isEmpty()) {
                    headerArtists = extractArtistsFromRuns(obj["subtitle"])
                }
            }
        }
        findAllKeys(root, "watchEndpoint") { obj ->
            if (audioPlaylistId == null) {
                val pid = obj["playlistId"]?.jsonPrimitive?.contentOrNull
                if (!pid.isNullOrBlank() && pid.startsWith("OLAK")) audioPlaylistId = pid
            }
        }
        fun normalizeAlbumTrack(t: TrackItem): TrackItem {
            val resolvedArtists = if (isPlaceholderArtists(t.artists) && headerArtists.isNotEmpty()) {
                headerArtists
            } else {
                t.artists
            }
            return t.copy(
                artists = resolvedArtists,
                thumbnailUrl = t.thumbnailUrl ?: thumb,
                album = t.album ?: AlbumRef(name = title, id = browseId),
            )
        }
        val tracks = mutableListOf<TrackItem>()
        findAllKeys(root, "musicResponsiveListItemRenderer") { obj ->
            (parseResponsiveListItem(obj) as? ParsedSearchItem.Track)?.track?.let { t ->
                if (tracks.none { it.videoId == t.videoId }) {
                    tracks += normalizeAlbumTrack(t)
                }
            }
        }
        val expectedFromSecSub = Regex("""(\d+)\s+songs?""", RegexOption.IGNORE_CASE)
            .find(secondSubtitle)?.groupValues?.getOrNull(1)?.toIntOrNull()
        val expectedCount = expectedFromSecSub
            ?: Regex("""(\d+)\s+songs?""", RegexOption.IGNORE_CASE)
                .find(root.toString())?.groupValues?.getOrNull(1)?.toIntOrNull()
            ?: 0
        // Fetch complete album playlist only if browse response truncated tracks
        val needsFullFetch = audioPlaylistId != null && (
            (expectedCount > tracks.size) || (expectedCount == 0 && tracks.size in 2..10)
            )
        if (needsFullFetch) {
            val plId = audioPlaylistId ?: ""
            val existingById = tracks.associateBy { it.videoId }
            val fullPl = fetchPlaylist(plId)
            if (fullPl != null && fullPl.tracks.size > tracks.size) {
                tracks.clear()
                fullPl.tracks.forEach { t ->
                    if (tracks.none { it.videoId == t.videoId }) {
                        val prev = existingById[t.videoId]
                        tracks += normalizeAlbumTrack(
                            t.copy(
                                duration = t.duration ?: prev?.duration,
                                durationSeconds = t.durationSeconds ?: prev?.durationSeconds,
                            ),
                        )
                    }
                }
            }
        }
        val cleanSub = stripPlayStatsText(subtitle)
        val yearMatch = Regex("""\b(19|20)\d{2}\b""").find(cleanSub)?.value
        val albumType = cleanSub.split('•', '·')
            .map { it.trim() }
            .firstOrNull { seg ->
                seg.equals("Single", true) || seg.equals("EP", true) || seg.equals("Album", true)
            }
            ?.let { if (it.equals("EP", true)) "EP" else it.replaceFirstChar { ch -> ch.uppercase() } }
            ?: if (tracks.size == 1) "Single" else "Album"
        val cleanSecond = stripPlayStatsText(secondSubtitle)
        val compactDur = compactReleaseDuration(cleanSecond)
            ?: tracks.singleOrNull()?.duration?.takeIf { it.isNotBlank() }
        return AlbumDetailData(
            browseId = browseId,
            title = title.ifBlank { "Album" },
            subtitle = cleanSub,
            albumType = albumType,
            description = desc,
            year = yearMatch,
            trackCount = tracks.size.coerceAtLeast(expectedCount),
            duration = compactDur,
            thumbnailUrl = thumb,
            audioPlaylistId = audioPlaylistId,
            artists = headerArtists,
            tracks = tracks,
        )
    }

    suspend fun fetchArtist(channelId: String): ArtistDetailData? = coroutineScope {
        val root = postMusicJson("browse", webRemixBody { put("browseId", channelId) }, retries = 2)
            ?: return@coroutineScope null
        var name = ""
        var desc: String? = null
        var thumb: String? = null
        var radioId: String? = null
        var shuffleId: String? = null

        findAllKeys(root, "musicImmersiveHeaderRenderer") { obj ->
            if (name.isBlank()) name = obj["title"]?.let(::runsText).orEmpty()
            if (desc.isNullOrBlank()) desc = obj["description"]?.let(::runsText)?.takeIf { it.isNotBlank() }
            if (thumb.isNullOrBlank()) thumb = obj["thumbnail"]?.let(::extractThumbUrl)
            if (radioId == null) radioId = obj["startRadioButton"]?.digStr("buttonRenderer", "navigationEndpoint", "watchEndpoint", "playlistId")
            if (shuffleId == null) shuffleId = obj["playButton"]?.digStr("buttonRenderer", "navigationEndpoint", "watchEndpoint", "playlistId")
        }
        if (name.isBlank() || thumb.isNullOrBlank()) {
            findAllKeys(root, "musicVisualHeaderRenderer") { obj ->
                if (name.isBlank()) name = obj["title"]?.let(::runsText).orEmpty()
                if (thumb.isNullOrBlank()) {
                    thumb = obj["foregroundThumbnail"]?.let(::extractThumbUrl) ?: obj["thumbnail"]?.let(::extractThumbUrl)
                }
            }
        }
        if (desc.isNullOrBlank()) {
            findAllKeys(root, "musicDescriptionShelfRenderer") { obj ->
                if (desc.isNullOrBlank()) {
                    desc = obj["description"]?.let(::runsText)?.takeIf { it.isNotBlank() }
                }
            }
        }

        val shelves = parseShelvesFromBrowse(root)
        var songsBrowseId: String? = null
        var songsParams: String? = null
        var albumsBrowseId: String? = null
        var albumsParams: String? = null
        var singlesBrowseId: String? = null
        var singlesParams: String? = null

        findAllKeys(root, "musicShelfRenderer") { obj ->
            val st = obj["title"]?.let(::runsText).orEmpty()
            if (st.contains("song", ignoreCase = true) && songsBrowseId == null) {
                songsBrowseId = obj["bottomEndpoint"]?.digStr("browseEndpoint", "browseId")
                songsParams = obj["bottomEndpoint"]?.digStr("browseEndpoint", "params")
            }
        }
        findAllKeys(root, "musicCarouselShelfRenderer") { obj ->
            val st = obj["header"]?.digStr("musicCarouselShelfBasicHeaderRenderer", "title", "runs", 0, "text").orEmpty()
            val moreNav = obj["header"]?.jsonObject
                ?.get("musicCarouselShelfBasicHeaderRenderer")?.jsonObject
                ?.get("moreContentButton")?.jsonObject
                ?.get("buttonRenderer")?.jsonObject
                ?.get("navigationEndpoint")
            val bid = moreNav?.digStr("browseEndpoint", "browseId")
            val prm = moreNav?.digStr("browseEndpoint", "params")
            if (st.contains("album", ignoreCase = true) && albumsBrowseId == null && bid != null) {
                albumsBrowseId = bid
                albumsParams = prm
            } else if ((st.contains("single", ignoreCase = true) || st.contains("ep", ignoreCase = true)) && singlesBrowseId == null && bid != null) {
                singlesBrowseId = bid
                singlesParams = prm
            }
        }

        val extraSongsDef = songsBrowseId?.let { bid ->
            async {
                val body = webRemixBody {
                    put("browseId", bid)
                    songsParams?.let { put("params", it) }
                }
                postMusicJson("browse", body, retries = 1)?.let(::parseShelvesFromBrowse).orEmpty()
            }
        }
        val extraAlbumsDef = albumsBrowseId?.let { bid ->
            async {
                val body = webRemixBody {
                    put("browseId", bid)
                    albumsParams?.let { put("params", it) }
                }
                postMusicJson("browse", body, retries = 1)?.let(::parseShelvesFromBrowse).orEmpty()
            }
        }
        val extraSinglesDef = singlesBrowseId?.let { bid ->
            async {
                val body = webRemixBody {
                    put("browseId", bid)
                    singlesParams?.let { put("params", it) }
                }
                postMusicJson("browse", body, retries = 1)?.let(::parseShelvesFromBrowse).orEmpty()
            }
        }

        val topSongs = (shelves.flatMap { it.tracks } + extraSongsDef?.await().orEmpty().flatMap { it.tracks })
            .distinctBy { it.videoId }
            .take(50)

        val inlineAlbums = shelves.filter { it.title.contains("album", ignoreCase = true) }.flatMap { it.items }
        val inlineSingles = shelves.filter { it.title.contains("single", ignoreCase = true) || it.title.contains("ep", ignoreCase = true) }.flatMap { it.items }
        val allCards = shelves.flatMap { it.items }

        val albums = (extraAlbumsDef?.await().orEmpty().flatMap { it.items } + inlineAlbums + allCards.filter {
            it.kind == "album" && inlineSingles.none { s -> (s.browseId ?: s.id) == (it.browseId ?: it.id) }
        }).filter { it.kind == "album" }.distinctBy { it.browseId ?: it.id }.map { card ->
            val sub = card.subtitle.trim()
            if (sub.matches(Regex("""(19|20)\d{2}"""))) card.copy(subtitle = "Album · $sub") else card
        }

        val singles = (extraSinglesDef?.await().orEmpty().flatMap { it.items } + inlineSingles)
            .filter { it.kind == "album" || it.kind == "playlist" }
            .distinctBy { it.browseId ?: it.id }

        val artists = allCards.filter { it.kind == "artist" }.map {
            it.copy(subtitle = stripPlayStatsText(it.subtitle))
        }.distinctBy { it.browseId ?: it.id }
        val playlists = allCards.filter { it.kind == "playlist" || it.kind == "video" }.distinctBy { it.id }

        ArtistDetailData(
            channelId = channelId,
            name = name.ifBlank { "Artist" },
            description = desc,
            subscribers = null,
            thumbnailUrl = thumb,
            shuffleId = shuffleId,
            radioId = radioId,
            topSongs = topSongs,
            songsBrowseId = songsBrowseId,
            albums = albums,
            singles = singles,
            videos = playlists,
            related = artists,
        )
    }

    suspend fun fetchPlaylist(playlistId: String): PlaylistDetailData? {
        val bid = if (playlistId.startsWith("VL") || playlistId.startsWith("MP")) playlistId else "VL$playlistId"
        val root = postMusicJson("browse", webRemixBody { put("browseId", bid) }, retries = 2) ?: return null
        var title = ""
        var desc: String? = null
        var author: String? = null
        var thumb: String? = null

        findAllKeys(root, "musicResponsiveHeaderRenderer") { obj ->
            title = obj["title"]?.let(::runsText).orEmpty()
            desc = obj["description"]?.let(::runsText)
            author = obj["subtitle"]?.let(::runsText)
            thumb = obj["thumbnail"]?.let(::extractThumbUrl)
        }
        val tracks = mutableListOf<TrackItem>()
        findAllKeys(root, "musicResponsiveListItemRenderer") { obj ->
            (parseResponsiveListItem(obj) as? ParsedSearchItem.Track)?.track?.let { t ->
                tracks += t
            }
        }
        return PlaylistDetailData(
            id = playlistId,
            title = title.ifBlank { "Playlist" },
            description = desc,
            author = author,
            trackCount = tracks.size,
            privacy = "Public",
            thumbnailUrl = thumb ?: tracks.firstOrNull()?.thumbnailUrl,
            tracks = tracks,
        )
    }

    suspend fun fetchPodcast(podcastId: String): PodcastDetailData? {
        val bid = if (podcastId.startsWith("MPSPP")) podcastId else "MPSPP$podcastId"
        val root = postMusicJson("browse", webRemixBody { put("browseId", bid) }, retries = 2) ?: return null
        var title = ""
        var author: String? = null
        var desc: String? = null
        var thumb: String? = null
        findAllKeys(root, "musicResponsiveHeaderRenderer") { obj ->
            title = obj["title"]?.let(::runsText).orEmpty()
            author = obj["subtitle"]?.let(::runsText)
            desc = obj["description"]?.let(::runsText)
            thumb = obj["thumbnail"]?.let(::extractThumbUrl)
        }
        val episodes = mutableListOf<PodcastEpisodeItem>()
        findAllKeys(root, "musicMultiRowListItemRenderer") { obj ->
            val vid = obj["onTap"]?.digStr("watchEndpoint", "videoId") ?: return@findAllKeys
            val epTitle = obj["title"]?.let(::runsText).orEmpty()
            val epSub = obj["subtitle"]?.let(::runsText).orEmpty()
            val epDesc = obj["description"]?.let(::runsText)
            val epThumb = obj["thumbnail"]?.let(::extractThumbUrl) ?: thumb
            if (epTitle.isNotBlank()) {
                episodes += PodcastEpisodeItem(
                    videoId = vid,
                    title = epTitle,
                    description = epDesc,
                    duration = epSub.substringAfter("·").trim().takeIf { it.isNotBlank() },
                    date = epSub.substringBefore("·").trim().takeIf { it.isNotBlank() },
                    thumbnailUrl = epThumb,
                    podcastId = podcastId,
                    podcastTitle = title,
                )
            }
        }
        return PodcastDetailData(
            id = podcastId,
            title = title.ifBlank { "Podcast" },
            author = author,
            description = desc,
            thumbnailUrl = thumb,
            episodes = episodes,
        )
    }

    suspend fun fetchWatchNextAndLyrics(
        videoId: String,
        playlistId: String? = null,
        titleHint: String = "",
        artistHint: String = "",
        durationSec: Long? = null,
    ): WatchNextResult = coroutineScope {
        val nextDef = async {
            val body = webRemixBody {
                put("videoId", videoId)
                put("playlistId", playlistId ?: "RDAMVM$videoId")
                put("isAudioOnly", true)
            }
            postMusicJson("next", body, retries = 2)
        }
        val lrcDef = async {
            if (titleHint.isNotBlank()) fetchLrcLibLyrics(titleHint, artistHint, durationSec) else null
        }

        val root = nextDef.await()
        val upNext = mutableListOf<TrackItem>()
        var lyricsBrowseId: String? = null
        if (root != null) {
            findAllKeys(root, "playlistPanelVideoRenderer") { obj ->
                val vid = obj["videoId"]?.jsonPrimitive?.contentOrNull ?: return@findAllKeys
                val title = obj["title"]?.let(::runsText).orEmpty()
                val rawArtist = obj["shortBylineText"]?.let(::runsText).orEmpty()
                val parsedArtists = extractArtistsFromRuns(obj["shortBylineText"])
                val dur = obj["lengthText"]?.let(::runsText)
                val thumb = obj["thumbnail"]?.let(::extractThumbUrl)
                if (title.isNotBlank() && vid != videoId && upNext.none { it.videoId == vid }) {
                    upNext += TrackItem(
                        videoId = vid,
                        title = title,
                        artists = parsedArtists.ifEmpty {
                            listOf(ArtistRef(name = stripPlayStatsText(rawArtist).ifBlank { "Artist" }))
                        },
                        duration = dur,
                        durationSeconds = parseDurationText(dur),
                        thumbnailUrl = thumb,
                        resultType = "song",
                    )
                }
            }

            findAllKeys(root, "tabRenderer") { obj ->
                val title = obj["title"]?.jsonPrimitive?.contentOrNull.orEmpty()
                if (title.equals("Lyrics", ignoreCase = true)) {
                    val bid = obj["endpoint"]?.digStr("browseEndpoint", "browseId")
                    if (!bid.isNullOrBlank()) lyricsBrowseId = bid
                }
            }
        }

        val ytLyrics = lyricsBrowseId?.let { fetchLyrics(it) }
        val lrcLyrics = lrcDef.await()

        fun hasNonLatinScript(l: LyricsData?): Boolean =
            l?.lines?.any { line -> line.text.any { ch -> ch.code > 0x024F && ch != '♪' } } == true

        // Always prefer native millisecond-synced timedLyricsData from ANDROID_MUSIC / YouTube Music.
        // Only fall back to LRCLIB synced lyrics if YT has no timestamps AND LRCLIB doesn't erase native Hindi/Tamil/etc. script with pure ASCII romanization.
        val ytHasNative = hasNonLatinScript(ytLyrics)
        val lrcHasNative = hasNonLatinScript(lrcLyrics)
        val chosenLyrics = when {
            ytLyrics?.synced == true -> ytLyrics
            lrcLyrics?.synced == true && (!ytHasNative || lrcHasNative) -> lrcLyrics
            ytLyrics != null -> ytLyrics
            else -> lrcLyrics
        }
        WatchNextResult(upNext = upNext, lyrics = chosenLyrics)
    }

    private suspend fun fetchLrcLibLyrics(title: String, artist: String, durationSec: Long?): LyricsData? =
        withContext(Dispatchers.IO) {
            val cleanTitle = title.replace(Regex("\\s*[\\(\\[](feat\\.|ft\\.|From|Official|Video|Audio|Remix|Lyrics).*?[\\)\\]]", RegexOption.IGNORE_CASE), "").trim()
                .ifBlank { title.trim() }
            val cleanArtist = artist.substringBefore(",").substringBefore("&").substringBefore("•").trim()

            // 1. Exact /api/get if artist & duration known
            if (cleanTitle.isNotBlank() && cleanArtist.isNotBlank()) {
                runCatching {
                    val url = HttpUrl.Builder()
                        .scheme("https")
                        .host("lrclib.net")
                        .addPathSegments("api/get")
                        .addQueryParameter("track_name", cleanTitle)
                        .addQueryParameter("artist_name", cleanArtist)
                        .apply { if (durationSec != null && durationSec > 0L) addQueryParameter("duration", durationSec.toString()) }
                        .build()
                    val req = Request.Builder().url(url).header("User-Agent", "ResonaAndroid/1.0").get().build()
                    okHttp.newCall(req).execute().use { resp ->
                        if (resp.isSuccessful) {
                            val o = json.parseToJsonElement(resp.body?.string().orEmpty()).jsonObject
                            parseLrcLibObject(o)?.takeIf { it.synced }?.let { return@withContext it }
                        }
                    }
                }
            }

            // 2. Fallback /api/search matching best synced result
            runCatching {
                val query = "$cleanTitle $cleanArtist".trim()
                val url = HttpUrl.Builder()
                    .scheme("https")
                    .host("lrclib.net")
                    .addPathSegments("api/search")
                    .addQueryParameter("q", query)
                    .build()
                val req = Request.Builder().url(url).header("User-Agent", "ResonaAndroid/1.0").get().build()
                okHttp.newCall(req).execute().use { resp ->
                    if (!resp.isSuccessful) return@use
                    val arr = json.parseToJsonElement(resp.body?.string().orEmpty()).jsonArray
                    val parsed = arr.mapNotNull { el -> parseLrcLibObject(el.jsonObject) }
                    val bestSynced = parsed.firstOrNull { it.synced }
                    if (bestSynced != null) return@withContext bestSynced
                    parsed.firstOrNull()?.let { return@withContext it }
                }
            }
            null
        }

    private fun parseLrcLibObject(obj: JsonObject): LyricsData? {
        val syncedRaw = obj["syncedLyrics"]?.jsonPrimitive?.contentOrNull?.trim().orEmpty()
        if (syncedRaw.isNotEmpty()) {
            val lrcRegex = Regex("\\[(\\d{1,2}):(\\d{2})(?:\\.(\\d{1,3}))?\\](.*)")
            val lines = syncedRaw.lines().mapNotNull { rawLine ->
                val m = lrcRegex.find(rawLine.trim()) ?: return@mapNotNull null
                val mins = m.groupValues[1].toLongOrNull() ?: return@mapNotNull null
                val secs = m.groupValues[2].toLongOrNull() ?: return@mapNotNull null
                val fracRaw = m.groupValues[3]
                val millis = when (fracRaw.length) {
                    0 -> 0L
                    1 -> fracRaw.toLong() * 100L
                    2 -> fracRaw.toLong() * 10L
                    else -> fracRaw.take(3).toLong()
                }
                val startMs = mins * 60_000L + secs * 1000L + millis
                val text = m.groupValues[4].trim()
                LyricLine(text = text, startTimeMs = startMs)
            }.sortedBy { it.startTimeMs ?: Long.MAX_VALUE }
            if (lines.isNotEmpty()) {
                return LyricsData(synced = true, source = "LRCLIB Sync", lines = lines)
            }
        }
        val plainRaw = obj["plainLyrics"]?.jsonPrimitive?.contentOrNull?.trim().orEmpty()
        if (plainRaw.isNotEmpty()) {
            return LyricsData(
                synced = false,
                source = "LRCLIB",
                lines = plainRaw.lines().map { LyricLine(text = it) },
                rawLyrics = plainRaw,
            )
        }
        return null
    }

    private suspend fun fetchLyrics(browseId: String): LyricsData? {
        val timedLines = mutableListOf<LyricLine>()
        var source: String? = null

        // 1. Mobile ANDROID_MUSIC browse returns native-script synced timedLyricsData arrays with ♪ instrumental markers
        val mobileBody = buildJsonObject {
            put("context", buildJsonObject {
                put("client", buildJsonObject {
                    put("clientName", "ANDROID_MUSIC")
                    put("clientVersion", "7.29.52")
                    put("osName", "Android")
                    put("osVersion", "14")
                    put("hl", "en")
                    put("gl", "IN")
                })
            })
            put("browseId", browseId)
        }.toString()
        val mobileRoot = postAndroidMusicJson("browse", mobileBody)
        if (mobileRoot != null) {
            extractTimedLyricsArrays(mobileRoot, timedLines) { src ->
                if (!src.isNullOrBlank()) source = src
            }
            if (timedLines.isNotEmpty()) {
                return LyricsData(
                    synced = true,
                    source = source ?: "Resona Lyrics",
                    lines = timedLines.sortedBy { it.startTimeMs ?: Long.MAX_VALUE },
                )
            }
        }

        // 2. Fallback to WEB_REMIX timedLyricsRenderer / plain LyricFind shelf
        val root = postMusicJson("browse", webRemixBody { put("browseId", browseId) }, retries = 2) ?: return null
        extractTimedLyricsArrays(root, timedLines) { src ->
            if (!src.isNullOrBlank()) source = src
        }
        findAllKeys(root, "timedLyricsRenderer") { obj ->
            source = obj["sourceMessage"]?.jsonPrimitive?.contentOrNull
            obj["lyricsData"]?.jsonArray?.forEach { el ->
                val o = el.jsonObject
                val text = o["lyricLine"]?.jsonPrimitive?.contentOrNull ?: return@forEach
                val cue = o["cueRange"]?.jsonObject
                val start = cue?.get("startTimeMilliseconds")?.jsonPrimitive?.longOrNull
                val end = cue?.get("endTimeMilliseconds")?.jsonPrimitive?.longOrNull
                if (timedLines.none { it.startTimeMs == start && it.text == text }) {
                    timedLines += LyricLine(text = text, startTimeMs = start, endTimeMs = end)
                }
            }
        }
        if (timedLines.isNotEmpty()) {
            return LyricsData(
                synced = true,
                source = source ?: "Resona Lyrics",
                lines = timedLines.sortedBy { it.startTimeMs ?: Long.MAX_VALUE },
            )
        }

        var plainText: String? = null
        findAllKeys(root, "musicDescriptionShelfRenderer") { obj ->
            plainText = obj["description"]?.let(::runsText)
            source = obj["footer"]?.let(::runsText)
        }
        val cleanPlain = plainText?.trim().orEmpty()
        if (cleanPlain.isEmpty()) return null
        val lines = cleanPlain.lines().map { LyricLine(text = it) }
        return LyricsData(synced = false, source = source, lines = lines, rawLyrics = cleanPlain)
    }

    private fun extractTimedLyricsArrays(
        el: JsonElement,
        out: MutableList<LyricLine>,
        onSource: (String?) -> Unit,
    ) {
        when (el) {
            is JsonObject -> {
                el["sourceMessage"]?.jsonPrimitive?.contentOrNull?.let(onSource)
                val arr = el["timedLyricsData"] as? JsonArray
                if (arr != null) {
                    arr.forEach { item ->
                        val o = item as? JsonObject ?: return@forEach
                        val text = o["lyricLine"]?.jsonPrimitive?.contentOrNull ?: return@forEach
                        val cue = o["cueRange"] as? JsonObject
                        val start = cue?.get("startTimeMilliseconds")?.jsonPrimitive?.contentOrNull?.toLongOrNull()
                            ?: cue?.get("startTimeMilliseconds")?.jsonPrimitive?.longOrNull
                        val end = cue?.get("endTimeMilliseconds")?.jsonPrimitive?.contentOrNull?.toLongOrNull()
                            ?: cue?.get("endTimeMilliseconds")?.jsonPrimitive?.longOrNull
                        if (out.none { it.startTimeMs == start && it.text == text }) {
                            out += LyricLine(text = text, startTimeMs = start, endTimeMs = end)
                        }
                    }
                }
                el.values.forEach { extractTimedLyricsArrays(it, out, onSource) }
            }
            is JsonArray -> el.forEach { extractTimedLyricsArrays(it, out, onSource) }
            else -> Unit
        }
    }

    @Volatile
    private var cachedVisitorData: String? = null

    private data class PlayerClientSpec(
        val name: String,
        val version: String,
        val clientIdHeader: String,
        val apiUserAgent: String,
        val streamUserAgent: String,
        val deviceMake: String? = null,
        val deviceModel: String? = null,
        val osName: String? = null,
        val osVersion: String? = null,
        val androidSdkVersion: Int? = null,
    )

    private fun fetchOrCachedVisitorData(apiUa: String, forceRefresh: Boolean = false): String? {
        if (!forceRefresh) {
            cachedVisitorData?.takeIf { it.isNotBlank() }?.let { return it }
        } else {
            cachedVisitorData = null
        }

        val fromVisitorApi = runCatching {
            val payload = buildJsonObject {
                put("context", buildJsonObject {
                    put("client", buildJsonObject {
                        put("clientName", "VISIONOS")
                        put("clientVersion", "1.02")
                        put("hl", "en")
                        put("gl", "IN")
                    })
                })
            }.toString()
            val req = Request.Builder()
                .url("https://www.youtube.com/youtubei/v1/visitor_id?prettyPrint=false")
                .header("Content-Type", "application/json")
                .header("User-Agent", apiUa)
                .post(payload.toRequestBody(jsonMedia))
                .build()
            okHttp.newCall(req).execute().use { resp ->
                if (!resp.isSuccessful) return@use null
                val raw = resp.body?.string().orEmpty()
                json.parseToJsonElement(raw).jsonObject
                    .digStr("responseContext", "visitorData")
                    ?.takeIf { it.isNotBlank() }
            }
        }.getOrNull()

        val vd = fromVisitorApi ?: runCatching {
            val req = Request.Builder()
                .url("https://www.youtube.com/sw.js_data")
                .header("User-Agent", apiUa)
                .get()
                .build()
            okHttp.newCall(req).execute().use { resp ->
                if (!resp.isSuccessful) return@use null
                extractVisitorDataFromSwJs(resp.body?.string().orEmpty(), json)
            }
        }.getOrNull()

        if (!vd.isNullOrBlank()) {
            cachedVisitorData = vd
        }
        return vd
    }

    private fun buildClientPlayerBody(videoId: String, spec: PlayerClientSpec, visitorData: String?): String =
        buildJsonObject {
            put("context", buildJsonObject {
                put("client", buildJsonObject {
                    put("clientName", spec.name)
                    put("clientVersion", spec.version)
                    put("userAgent", spec.apiUserAgent)
                    if (!visitorData.isNullOrBlank()) put("visitorData", visitorData)
                    spec.deviceMake?.let { put("deviceMake", it) }
                    spec.deviceModel?.let { put("deviceModel", it) }
                    spec.osName?.let { put("osName", it) }
                    spec.osVersion?.let { put("osVersion", it) }
                    spec.androidSdkVersion?.let { put("androidSdkVersion", it) }
                    put("hl", "en")
                    put("gl", "IN")
                })
            })
            put("videoId", videoId)
            put("contentCheckOk", true)
            put("racyCheckOk", true)
        }.toString()

    /**
     * Resolves a direct progressive audio stream (preferring non-DASH full M4A/AAC or Opus)
     * using PO-token-free VISIONOS + visitorData first, and verifies BOTH deep byte-range (1.2 MB)
     * and open GET so ExoPlayer never stalls or hits 403 mid-track.
     */
    suspend fun resolveAudioStream(
        videoId: String,
        preferBestM4a: Boolean = true,
        excludedClients: Set<String> = emptySet(),
    ): ResolvedStreamInfo? =
        withContext(Dispatchers.IO) {
            val visionUa = "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15"
            val chromeUa = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/135.0.0.0 Safari/537.36"
            val specs = listOf(
                PlayerClientSpec(
                    name = "VISIONOS",
                    version = "1.02",
                    clientIdHeader = "101",
                    apiUserAgent = visionUa,
                    streamUserAgent = chromeUa,
                    deviceMake = "Apple",
                    deviceModel = "RealityDevice17,1",
                    osName = "visionOS",
                    osVersion = "26.5.23O471",
                ),
                PlayerClientSpec(
                    name = "ANDROID_VR",
                    version = "1.65.10",
                    clientIdHeader = "28",
                    apiUserAgent = "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip",
                    streamUserAgent = "com.google.android.apps.youtube.vr.oculus/1.65.10 (Linux; U; Android 12L; eureka-user Build/SQ3A.220605.009.A1) gzip",
                    deviceMake = "Oculus",
                    deviceModel = "Quest 3",
                    osName = "Android",
                    osVersion = "12L",
                    androidSdkVersion = 32,
                ),
                PlayerClientSpec(
                    name = "IOS",
                    version = "21.26.4",
                    clientIdHeader = "5",
                    apiUserAgent = "com.google.ios.youtube/21.26.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X)",
                    streamUserAgent = "com.google.ios.youtube/21.26.4 (iPhone16,2; U; CPU iOS 18_3_2 like Mac OS X)",
                    deviceMake = "Apple",
                    deviceModel = "iPhone16,2",
                    osName = "iPhone",
                    osVersion = "18.3.2.22D82",
                ),
                PlayerClientSpec(
                    name = "ANDROID_TESTSUITE",
                    version = "1.9",
                    clientIdHeader = "30",
                    apiUserAgent = "com.google.android.youtube/1.9 (Linux; U; Android 11) gzip",
                    streamUserAgent = "com.google.android.youtube/1.9 (Linux; U; Android 11) gzip",
                    osName = "Android",
                    osVersion = "11",
                ),
                PlayerClientSpec(
                    name = "ANDROID_MUSIC",
                    version = "7.29.52",
                    clientIdHeader = "21",
                    apiUserAgent = "com.google.android.apps.youtube.music/7.29.52 (Linux; U; Android 14) gzip",
                    streamUserAgent = "com.google.android.apps.youtube.music/7.29.52 (Linux; U; Android 14) gzip",
                    osName = "Android",
                    osVersion = "14",
                ),
            ).filterNot { it.name in excludedClients }

            var visitorData = fetchOrCachedVisitorData(visionUa)

            for (spec in specs) {
                val maxAttempts = if (spec.name == "VISIONOS") 3 else 1
                for (attempt in 0 until maxAttempts) {
                    if (attempt > 0) {
                        visitorData = fetchOrCachedVisitorData(visionUa, forceRefresh = true)
                    }
                    val respObj = runCatching {
                        val body = buildClientPlayerBody(videoId, spec, visitorData)
                        val req = Request.Builder()
                            .url("https://www.youtube.com/youtubei/v1/player?prettyPrint=false")
                            .header("Content-Type", "application/json")
                            .header("User-Agent", spec.apiUserAgent)
                            .header("X-YouTube-Client-Name", spec.clientIdHeader)
                            .header("X-YouTube-Client-Version", spec.version)
                            .apply {
                                if (!visitorData.isNullOrBlank()) header("X-Goog-Visitor-Id", visitorData)
                            }
                            .post(body.toRequestBody(jsonMedia))
                            .build()
                        okHttp.newCall(req).execute().use { resp ->
                            if (!resp.isSuccessful) return@use null
                            val raw = resp.body?.string().orEmpty()
                            if (raw.isBlank()) null else json.parseToJsonElement(raw).jsonObject
                        }
                    }.getOrNull() ?: continue

                    val statusStr = respObj["playabilityStatus"]?.digStr("status")
                    if (statusStr == "LOGIN_REQUIRED") {
                        cachedVisitorData = null
                        continue
                    }

                    val streaming = respObj["streamingData"]?.jsonObject ?: continue
                    val adaptive = streaming["adaptiveFormats"]?.jsonArray.orEmpty()
                    val regular = streaming["formats"]?.jsonArray.orEmpty()

                    val audioFormats = (adaptive + regular).mapNotNull { el ->
                        val o = el.jsonObject
                        val url = o["url"]?.jsonPrimitive?.contentOrNull ?: return@mapNotNull null
                        val mime = o["mimeType"]?.jsonPrimitive?.contentOrNull.orEmpty()
                        if (!mime.startsWith("audio/")) return@mapNotNull null
                        val itag = o["itag"]?.jsonPrimitive?.intOrNull ?: 0
                        val bitrate = (o["bitrate"]?.jsonPrimitive?.intOrNull ?: 128000) / 1000
                        val durMs = o["approxDurationMs"]?.jsonPrimitive?.longOrNull ?: 0L
                        val clen = o["contentLength"]?.jsonPrimitive?.contentOrNull?.toLongOrNull() ?: 0L
                        val score = when {
                            preferBestM4a && itag == 140 -> 500
                            preferBestM4a && itag == 141 -> 600
                            !preferBestM4a && itag == 251 -> 450
                            mime.contains("mp4") -> 350 + bitrate
                            else -> 200 + bitrate
                        }
                        Pair(
                            score,
                            ResolvedStreamInfo(
                                videoId = videoId,
                                url = url,
                                mimeType = mime.substringBefore(";"),
                                bitrateKbps = bitrate,
                                durationMs = durMs,
                                contentLength = clen,
                                userAgent = spec.streamUserAgent,
                                clientName = spec.name,
                            ),
                        )
                    }.sortedByDescending { it.first }

                    var hadProbeFailure = false
                    for ((_, candidate) in audioFormats) {
                        if (verifyPlayableStream(candidate.url, spec.streamUserAgent, candidate.contentLength)) {
                            return@withContext candidate
                        }
                        hadProbeFailure = true
                    }
                    // Clear potentially poisoned visitorData (e.g. experiment-gated 403 at >1 MB) so next attempt refreshes
                    if (hadProbeFailure) {
                        cachedVisitorData = null
                    }
                }
            }
            null
        }

    private fun verifyPlayableStream(url: String, ua: String, contentLength: Long): Boolean = runCatching {
        if (!isSafeHttpsUrl(url)) return@runCatching false
        // Single deep range probe past the 1 MB unauthenticated preview cap cuts startup latency in half
        val rangeHeader = if (contentLength > 1_300_000L) "bytes=1200000-1208191" else "bytes=0-32767"
        val rangeReq = Request.Builder()
            .url(url)
            .header("User-Agent", ua)
            .header("Range", rangeHeader)
            .get()
            .build()
        okHttp.newCall(rangeReq).execute().use { resp ->
            resp.code in 200..299
        }
    }.getOrDefault(false)

    // --- JSON Parsing Helpers ---

    private sealed class ParsedSearchItem {
        data class Track(val track: TrackItem) : ParsedSearchItem()
        data class Card(val card: MediaCardItem) : ParsedSearchItem()
    }

    private fun parseShelvesFromBrowse(root: JsonObject): List<CatalogShelf> {
        val out = mutableListOf<CatalogShelf>()
        findAllKeys(root, "musicCarouselShelfRenderer") { obj ->
            val title = obj["header"]?.digStr("musicCarouselShelfBasicHeaderRenderer", "title", "runs", 0, "text")
                ?: obj["header"]?.digStr("musicCarouselShelfBasicHeaderRenderer", "title", "simpleText")
                ?: obj["header"]?.let { runsText(it) }
                ?: ""
            val items = mutableListOf<MediaCardItem>()
            val tracks = mutableListOf<TrackItem>()
            obj["contents"]?.jsonArray?.forEach { entry ->
                val eObj = entry.jsonObject
                eObj["musicTwoRowItemRenderer"]?.jsonObject?.let { cardObj ->
                    parseTwoRowCard(cardObj)?.let { items += it }
                }
                eObj["musicResponsiveListItemRenderer"]?.jsonObject?.let { rowObj ->
                    when (val p = parseResponsiveListItem(rowObj)) {
                        is ParsedSearchItem.Track -> tracks += p.track
                        is ParsedSearchItem.Card -> items += p.card
                        null -> Unit
                    }
                }
            }
            if (items.isNotEmpty() || tracks.isNotEmpty()) {
                val safeTitle = title.trim().ifBlank { if (tracks.isNotEmpty()) "Quick Picks" else "Discover More" }
                out += CatalogShelf(title = safeTitle, items = items, tracks = tracks)
            }
        }
        findAllKeys(root, "musicShelfRenderer") { obj ->
            val title = obj["title"]?.let(::runsText)?.trim().orEmpty()
            val items = mutableListOf<MediaCardItem>()
            val tracks = mutableListOf<TrackItem>()
            obj["contents"]?.jsonArray?.forEach { entry ->
                val eObj = entry.jsonObject
                eObj["musicResponsiveListItemRenderer"]?.jsonObject?.let { rowObj ->
                    when (val p = parseResponsiveListItem(rowObj)) {
                        is ParsedSearchItem.Track -> tracks += p.track
                        is ParsedSearchItem.Card -> items += p.card
                        null -> Unit
                    }
                }
            }
            if (items.isNotEmpty() || tracks.isNotEmpty()) {
                out += CatalogShelf(title = title.ifBlank { "Songs" }, items = items, tracks = tracks)
            }
        }
        findAllKeys(root, "gridRenderer") { grid ->
            val title = grid["header"]?.digStr("gridHeaderRenderer", "title", "runs", 0, "text")
                ?: grid["header"]?.digStr("gridHeaderRenderer", "title", "simpleText")
                .orEmpty()
            val items = mutableListOf<MediaCardItem>()
            grid["items"]?.jsonArray?.forEach { entry ->
                entry.jsonObject["musicTwoRowItemRenderer"]?.jsonObject?.let { cardObj ->
                    parseTwoRowCard(cardObj)?.let { items += it }
                }
            }
            if (items.isNotEmpty()) {
                out += CatalogShelf(title = title.ifBlank { "Releases" }, items = items)
            }
        }
        return out
    }

    private fun findFirstContinuationToken(el: JsonElement): String? {
        var found: String? = null
        findAllKeys(el, "nextContinuationData") { obj ->
            if (found == null) found = obj["continuation"]?.jsonPrimitive?.contentOrNull
        }
        if (found == null) {
            findAllKeys(el, "continuationCommand") { obj ->
                if (found == null) found = obj["token"]?.jsonPrimitive?.contentOrNull
            }
        }
        return found
    }

    private fun hasExplicitBadge(obj: JsonObject): Boolean {
        var explicit = false
        findAllKeys(obj, "musicInlineBadgeRenderer") { badge ->
            val iconType = badge["icon"]?.digStr("iconType").orEmpty()
            val label = badge["accessibilityData"]?.digStr("accessibilityData", "label").orEmpty()
            if (iconType.contains("EXPLICIT", ignoreCase = true) || label.contains("EXPLICIT", ignoreCase = true)) {
                explicit = true
            }
        }
        if (!explicit) {
            findAllKeys(obj, "metadataBadgeRenderer") { badge ->
                val iconType = badge["icon"]?.digStr("iconType").orEmpty()
                val label = badge["label"]?.jsonPrimitive?.contentOrNull.orEmpty()
                val tooltip = badge["tooltip"]?.jsonPrimitive?.contentOrNull.orEmpty()
                if (iconType.contains("EXPLICIT", ignoreCase = true) ||
                    label.equals("Explicit", ignoreCase = true) ||
                    label.equals("E", ignoreCase = true) ||
                    tooltip.contains("Explicit", ignoreCase = true)
                ) {
                    explicit = true
                }
            }
        }
        return explicit
    }

    private fun parseTwoRowCard(obj: JsonObject): MediaCardItem? {
        val title = obj["title"]?.let(::runsText)?.trim().orEmpty()
        if (title.isEmpty()) return null
        val subtitle = stripPlayStatsText(obj["subtitle"]?.let(::runsText)?.trim().orEmpty())
        val thumb = obj["thumbnailRenderer"]?.let(::extractThumbUrl)
        val nav = obj["navigationEndpoint"]?.jsonObject
        val videoId = nav?.digStr("watchEndpoint", "videoId")
        val playlistId = nav?.digStr("watchEndpoint", "playlistId")
        val browseId = nav?.digStr("browseEndpoint", "browseId")
        val kind = when {
            !videoId.isNullOrBlank() -> "song"
            browseId?.startsWith("UC") == true -> "artist"
            browseId?.startsWith("MPRE") == true -> "album"
            browseId?.startsWith("MPSPP") == true -> "podcast"
            else -> "playlist"
        }
        return MediaCardItem(
            kind = kind,
            id = videoId ?: browseId ?: title,
            title = title,
            subtitle = subtitle,
            thumbnailUrl = thumb,
            browseId = browseId,
            videoId = videoId,
            playlistId = playlistId,
            isExplicit = hasExplicitBadge(obj),
        )
    }

    private fun parseResponsiveListItem(obj: JsonObject): ParsedSearchItem? {
        val thumb = obj["thumbnail"]?.let(::extractThumbUrl)
        val cols = obj["flexColumns"]?.jsonArray.orEmpty()
        val col0 = cols.getOrNull(0)?.jsonObject?.get("musicResponsiveListItemFlexColumnRenderer")?.jsonObject?.get("text")
        val col1 = cols.getOrNull(1)?.jsonObject?.get("musicResponsiveListItemFlexColumnRenderer")?.jsonObject?.get("text")
        val title = col0?.let(::runsText)?.trim().orEmpty()
        if (title.isEmpty()) return null
        val sub = col1?.let(::runsText)?.trim().orEmpty()

        val vid = obj["overlay"]?.digStr("musicItemThumbnailOverlayRenderer", "content", "musicPlayButtonRenderer", "playNavigationEndpoint", "watchEndpoint", "videoId")
            ?: obj["navigationEndpoint"]?.digStr("watchEndpoint", "videoId")
        val bid = obj["navigationEndpoint"]?.digStr("browseEndpoint", "browseId")
            ?: col0?.let(::firstBrowseId)

        if (!vid.isNullOrBlank()) {
            val parts = sub.split('•', '·').map { it.trim() }.filter { it.isNotEmpty() }
            val fixedDurationTxt = obj["fixedColumns"]?.jsonArray
                ?.firstOrNull()?.jsonObject
                ?.get("musicResponsiveListItemFixedColumnRenderer")?.jsonObject
                ?.get("text")?.let(::runsText)?.trim()
                ?.takeIf { it.matches(Regex("""\d+:\d+(?::\d+)?""")) }
            val durationTxt = parts.lastOrNull { it.matches(Regex("""\d+:\d+(?::\d+)?""")) }
                ?: fixedDurationTxt
            val parsedArtists = extractArtistsFromRuns(col1)
            val fallbackArtist = parts.firstOrNull { seg ->
                !seg.equals("Song", true) &&
                    !seg.equals("Video", true) &&
                    !isStatsSegment(seg) &&
                    seg != durationTxt
            }
            val finalArtists = parsedArtists.ifEmpty {
                val cleanNames = stripPlayStatsText(fallbackArtist.orEmpty())
                    .split(Regex("\\s*(?:,|&|\\band\\b)\\s*"))
                    .map { it.trim() }
                    .filter { it.isNotBlank() }
                if (cleanNames.isNotEmpty()) cleanNames.map { ArtistRef(name = it) }
                else listOf(ArtistRef(name = "Artist", id = col1?.let(::firstBrowseId)))
            }
            val resultType = if (sub.contains("Video", ignoreCase = true)) "video" else "song"
            return ParsedSearchItem.Track(
                TrackItem(
                    videoId = vid,
                    title = title,
                    artists = finalArtists,
                    duration = durationTxt,
                    durationSeconds = parseDurationText(durationTxt),
                    thumbnailUrl = thumb,
                    isExplicit = hasExplicitBadge(obj),
                    resultType = resultType,
                ),
            )
        }

        if (!bid.isNullOrBlank()) {
            val kind = when {
                bid.startsWith("UC") -> "artist"
                bid.startsWith("MPRE") -> "album"
                bid.startsWith("MPSPP") -> "podcast"
                else -> "playlist"
            }
            return ParsedSearchItem.Card(
                MediaCardItem(
                    kind = kind,
                    id = bid,
                    title = title,
                    subtitle = stripPlayStatsText(sub),
                    thumbnailUrl = thumb,
                    browseId = bid,
                ),
            )
        }
        return null
    }

    private fun parseMoodGroups(root: JsonObject): List<MoodCategoryGroup> {
        val groups = mutableListOf<MoodCategoryGroup>()
        findAllKeys(root, "gridRenderer") { grid ->
            val hdrObj = grid["header"]?.jsonObject?.get("gridHeaderRenderer")?.jsonObject
            val title = hdrObj?.get("title")?.let(::runsText)?.trim().orEmpty()
                .ifBlank { if (groups.isEmpty()) "Moods & Moments" else "Genres" }
            val items = grid["items"]?.jsonArray.orEmpty().mapNotNull { el ->
                val btn = el.jsonObject["musicNavigationButtonRenderer"]?.jsonObject ?: return@mapNotNull null
                val label = btn["buttonText"]?.let(::runsText)?.trim().orEmpty()
                val params = btn["clickCommand"]?.digStr("browseEndpoint", "params").orEmpty()
                val color = btn["solid"]?.jsonObject?.get("leftStripeColor")?.jsonPrimitive?.longOrNull ?: 0xFF16E69DL
                if (label.isNotEmpty() && params.isNotEmpty()) {
                    MoodItem(title = label, params = params, colorHex = color)
                } else null
            }
            if (items.isNotEmpty()) {
                groups += MoodCategoryGroup(title = title, items = items)
            }
        }
        if (groups.none { !it.title.contains("Mood", ignoreCase = true) }) {
            groups += defaultMoodGroupsFallback().last()
        }
        return groups
    }

    private fun defaultMoodGroupsFallback(): List<MoodCategoryGroup> = listOf(
        MoodCategoryGroup(
            title = "Moods & Moments",
            items = listOf(
                MoodItem("Chill", "ggMPOg1uX1JOQWZFeDByc2Jm", "Unwind & easy listening"),
                MoodItem("Energize", "ggMPOg1uX2lRZUZiMnNrQnJW", "Upbeat high-tempo boost"),
                MoodItem("Focus", "ggMPOg1uX0UzV2V2Y2V2Y2V2", "Deep work & flow"),
                MoodItem("Feel good", "ggMPOg1uX1NPTV9GRUVMX0dPT0Q", "Bright uplifting hits"),
                MoodItem("Commute", "ggMPOg1uX1NPTV9DT01NVVRF", "Roadtrip & daily drive"),
                MoodItem("Workout", "ggMPOg1uX1NPTV9XT1JLT1VU", "High-BPM cardio & lift"),
                MoodItem("Party", "ggMPOg1uX1NPTV9QQVJUWQ", "Dancefloor & late nights"),
                MoodItem("Romance", "ggMPOg1uX1NPTV9ST01BTkNF", "Love ballads & slow jams"),
                MoodItem("Sad", "ggMPOg1uX1NPTV9TQUQ", "Rainy & introspective"),
                MoodItem("Sleep", "ggMPOg1uX1NPTV9TTEVFUA", "Calm ambient & drift"),
            ),
        ),
        MoodCategoryGroup(
            title = "Genres",
            items = listOf(
                MoodItem("Bollywood", "ggMPOg1uX1JOQWZFeDByc2Jm", "Cinema hits & classics"),
                MoodItem("Indian Pop", "ggMPOg1uX2lRZUZiMnNrQnJW", "Modern I-Pop & indie"),
                MoodItem("Hip-Hop", "ggMPOg1uX1NPTV9ISVBfSE9Q", "Desi & global bars"),
                MoodItem("Pop", "ggMPOg1uX1NPTV9QT1A", "Chart-topping pop"),
                MoodItem("Punjabi", "ggMPOg1uX1NPTV9QVU5KQUJJ", "Bhangra & urban beats"),
                MoodItem("Rock", "ggMPOg1uX1NPTV9ST0NL", "Alt, classic & indie rock"),
                MoodItem("Dance & Electronic", "ggMPOg1uX1NPTV9FREM", "House, EDM & synth"),
                MoodItem("Ghazal & Sufi", "ggMPOg1uX1NPTV9TVUZJ", "Soulful poetry & calm"),
                MoodItem("R&B & Soul", "ggMPOg1uX1NPTV9STkI", "Warm grooves & vocals"),
                MoodItem("Tamil", "ggMPOg1uX1NPTV9UQU1JTA", "Kollywood & indie"),
                MoodItem("Telugu", "ggMPOg1uX1NPTV9URUxVR1U", "Tollywood & melodies"),
                MoodItem("Classical", "ggMPOg1uX1NPTV9DTEFTU0lD", "Hindustani & orchestral"),
            ),
        ),
    )

    companion object {
        fun upgradeThumbUrl(raw: String?, size: Int = 480): String? {
            val url = raw?.trim().orEmpty()
            if (url.isEmpty()) return null
            if (url.contains("googleusercontent.com") || url.contains("yt3.ggpht.com")) {
                val replaced = url.replace(Regex("=(?:w\\d+-h\\d+|s\\d+)[^/?#]*"), "=w$size-h$size-l90-rj")
                return if (replaced != url) replaced
                else if (!url.substringAfterLast("/").contains("=")) "$url=w$size-h$size-l90-rj"
                else url
            }
            return url
        }

        private fun parseDurationText(raw: String?): Long? {
            val txt = raw?.trim().orEmpty()
            if (txt.isEmpty()) return null
            val parts = txt.split(":").mapNotNull { it.toLongOrNull() }
            return when (parts.size) {
                2 -> parts[0] * 60 + parts[1]
                3 -> parts[0] * 3600 + parts[1] * 60 + parts[2]
                else -> null
            }
        }
    }

    private fun extractThumbUrl(el: JsonElement): String? {
        var best: String? = null
        var bestW = -1
        findAllKeys(el, "thumbnails") { _ -> }
        val list = mutableListOf<Pair<Int, String>>()
        collectThumbEntries(el, list)
        for ((w, u) in list) {
            if (w >= bestW) {
                bestW = w
                best = u
            }
        }
        return upgradeThumbUrl(best, size = 720)
    }

    private fun collectThumbEntries(el: JsonElement, out: MutableList<Pair<Int, String>>) {
        when (el) {
            is JsonObject -> {
                val url = el["url"]?.jsonPrimitive?.contentOrNull
                if (!url.isNullOrBlank() && url.startsWith("http")) {
                    val w = el["width"]?.jsonPrimitive?.intOrNull ?: 0
                    out += w to url
                }
                el.values.forEach { collectThumbEntries(it, out) }
            }
            is JsonArray -> el.forEach { collectThumbEntries(it, out) }
            else -> Unit
        }
    }

    private fun isStatsSegment(text: String): Boolean {
        val t = text.trim()
        return t.contains(Regex("""(?i)\b(plays?|views?|monthly listeners?|monthly audience|audience|listeners?|subscribers?|watching)\b"""))
    }

    private fun extractArtistsFromRuns(el: JsonElement?): List<ArtistRef> {
        val runs = (el as? JsonObject)?.get("runs") as? JsonArray ?: return emptyList()
        val out = mutableListOf<ArtistRef>()
        var hitNonArtistSection = false
        for (item in runs) {
            val obj = item as? JsonObject ?: continue
            val rawTxt = obj["text"]?.jsonPrimitive?.contentOrNull.orEmpty()
            val txt = rawTxt.trim()
            if (txt == "•" || txt == "·") {
                if (out.isNotEmpty()) hitNonArtistSection = true
                continue
            }
            if (hitNonArtistSection || isStatsSegment(txt) || txt.matches(Regex("\\d+:\\d+(?::\\d+)?"))) {
                continue
            }
            if (txt.equals("Song", true) || txt.equals("Video", true) || txt == "," || txt == "&" || txt.isEmpty()) {
                continue
            }
            val browseId = obj["navigationEndpoint"]?.digStr("browseEndpoint", "browseId")
            val isChannel = browseId?.startsWith("UC") == true || (browseId?.startsWith("FE") == false && browseId.startsWith("MPRE") != true)
            if (browseId != null && browseId.startsWith("MPRE")) {
                hitNonArtistSection = true
                continue
            }
            if (browseId != null && isChannel) {
                if (out.none { it.name.equals(txt, ignoreCase = true) }) {
                    out += ArtistRef(name = txt, id = browseId)
                }
            } else if (out.isEmpty()) {
                val cleaned = stripPlayStatsText(txt)
                cleaned.split(Regex("\\s*(?:,|&|\\band\\b)\\s*"))
                    .map { it.trim() }
                    .filter { it.isNotBlank() && !isStatsSegment(it) }
                    .forEach { name ->
                        if (out.none { it.name.equals(name, ignoreCase = true) }) {
                            out += ArtistRef(name = name, id = null)
                        }
                    }
            }
        }
        return out
    }

    private fun runsText(el: JsonElement): String {
        val runs = (el as? JsonObject)?.get("runs") as? JsonArray ?: return ""
        return runs.mapNotNull { (it as? JsonObject)?.get("text")?.jsonPrimitive?.contentOrNull }
            .joinToString("")
    }

    private fun firstBrowseId(el: JsonElement): String? {
        var found: String? = null
        findAllKeys(el, "browseEndpoint") { obj ->
            if (found == null) found = obj["browseId"]?.jsonPrimitive?.contentOrNull
        }
        return found
    }

    private fun findAllKeys(el: JsonElement, targetKey: String, onMatch: (JsonObject) -> Unit) {
        when (el) {
            is JsonObject -> {
                el[targetKey]?.let { hit ->
                    if (hit is JsonObject) onMatch(hit)
                }
                el.values.forEach { findAllKeys(it, targetKey, onMatch) }
            }
            is JsonArray -> el.forEach { findAllKeys(it, targetKey, onMatch) }
            else -> Unit
        }
    }

    private fun JsonElement.digStr(vararg path: Any): String? {
        var cur: JsonElement? = this
        for (step in path) {
            cur = when (step) {
                is String -> (cur as? JsonObject)?.get(step)
                is Int -> (cur as? JsonArray)?.getOrNull(step)
                else -> null
            } ?: return null
        }
        return (cur as? JsonPrimitive)?.contentOrNull
    }
}
