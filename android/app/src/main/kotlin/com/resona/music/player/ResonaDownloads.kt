package com.resona.music.player

import android.content.Context
import com.resona.music.model.ResolvedStreamInfo
import com.resona.music.model.TrackItem
import com.resona.music.model.isSafeHttpsUrl
import com.resona.music.model.isValidVideoId
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.Serializable
import kotlinx.serialization.json.Json
import com.resona.music.data.sortIpv6First
import okhttp3.Dns
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.net.InetAddress
import java.util.concurrent.TimeUnit

private const val MAX_DOWNLOAD_BYTES = 150L * 1024L * 1024L
private const val MAX_ARTWORK_BYTES = 10L * 1024L * 1024L

@Serializable
private data class DownloadManifest(
    val tracks: List<TrackItem> = emptyList(),
)

/**
 * Manages permanent user-initiated offline downloads inside app-private filesDir/downloads/.
 * Completely isolated from the 10-day auto-evicting playback cache.
 */
object ResonaDownloads {
    private val json = Json {
        ignoreUnknownKeys = true
        encodeDefaults = true
    }
    private val lock = Any()
    private val httpClient = OkHttpClient.Builder()
        .dns(object : Dns {
            override fun lookup(hostname: String): List<InetAddress> =
                sortIpv6First(Dns.SYSTEM.lookup(hostname))
        })
        .connectTimeout(12, TimeUnit.SECONDS)
        .readTimeout(45, TimeUnit.SECONDS)
        .retryOnConnectionFailure(true)
        .build()

    private val _downloads = MutableStateFlow<List<TrackItem>>(emptyList())
    val downloads: StateFlow<List<TrackItem>> = _downloads.asStateFlow()

    private val _downloadingIds = MutableStateFlow<Set<String>>(emptySet())
    val downloadingIds: StateFlow<Set<String>> = _downloadingIds.asStateFlow()

    @Volatile
    private var loaded = false

    fun downloadsDir(context: Context): File =
        File(context.applicationContext.filesDir, "downloads").apply { mkdirs() }

    private fun manifestFile(context: Context): File = File(downloadsDir(context), "manifest.json")

    private fun audioFile(context: Context, videoId: String): File? {
        if (!isValidVideoId(videoId)) return null
        val dir = downloadsDir(context)
        val candidate = File(dir, "$videoId.audio").canonicalFile
        return candidate.takeIf { it.parentFile == dir.canonicalFile }
    }

    private fun artworkFile(context: Context, videoId: String): File? {
        if (!isValidVideoId(videoId)) return null
        val dir = downloadsDir(context)
        val candidate = File(dir, "$videoId.img").canonicalFile
        return candidate.takeIf { it.parentFile == dir.canonicalFile }
    }

    fun ensureLoaded(context: Context) {
        if (loaded) return
        synchronized(lock) {
            if (loaded) return
            val file = manifestFile(context)
            val parsed = runCatching {
                if (file.isFile) json.decodeFromString(DownloadManifest.serializer(), file.readText()).tracks
                else emptyList()
            }.getOrDefault(emptyList())
            val valid = parsed.filter { t -> audioFile(context, t.videoId)?.let { it.isFile && it.length() > 0L } == true }
            _downloads.value = valid
            if (valid.size != parsed.size) {
                persistLocked(context, valid)
            }
            loaded = true
        }
    }

    private fun persistLocked(context: Context, list: List<TrackItem>) {
        runCatching {
            val file = manifestFile(context)
            val tmp = File(file.parentFile, "${file.name}.tmp")
            tmp.writeText(json.encodeToString(DownloadManifest.serializer(), DownloadManifest(list)))
            if (!tmp.renameTo(file)) {
                file.writeText(json.encodeToString(DownloadManifest.serializer(), DownloadManifest(list)))
                tmp.delete()
            }
        }
    }

    fun isDownloaded(context: Context, videoId: String): Boolean {
        ensureLoaded(context)
        return audioFile(context, videoId)?.let { it.isFile && it.length() > 0L } == true
    }

    fun downloadedIdSet(context: Context): Set<String> {
        ensureLoaded(context)
        return _downloads.value.map { it.videoId }.toSet()
    }

    fun localFileFor(context: Context, videoId: String): File? {
        ensureLoaded(context)
        return audioFile(context, videoId)?.takeIf { it.isFile && it.length() > 0L }
    }

    fun localArtworkFor(context: Context, videoId: String): File? {
        ensureLoaded(context)
        return artworkFile(context, videoId)?.takeIf { it.isFile && it.length() > 0L }
    }

    fun totalSizeBytes(context: Context): Long {
        val dir = downloadsDir(context)
        return dir.walkTopDown().filter { it.isFile && !it.name.endsWith(".tmp") }.sumOf { it.length() }
    }

    suspend fun downloadTrack(
        context: Context,
        track: TrackItem,
        stream: ResolvedStreamInfo,
        onProgress: ((downloadedBytes: Long, totalBytes: Long) -> Unit)? = null,
    ): Result<File> = withContext(Dispatchers.IO) {
        ensureLoaded(context)
        if (!isValidVideoId(track.videoId)) {
            return@withContext Result.failure(IllegalArgumentException("Invalid track ID"))
        }
        if (!isSafeHttpsUrl(stream.url)) {
            return@withContext Result.failure(IllegalArgumentException("Insecure stream URL"))
        }
        val target = audioFile(context, track.videoId)
            ?: return@withContext Result.failure(IllegalArgumentException("Invalid download destination"))
        if (target.isFile && target.length() > 0L) {
            return@withContext Result.success(target)
        }

        _downloadingIds.value = _downloadingIds.value + track.videoId
        val tmp = File(target.parentFile, "${target.name}.tmp")
        try {
            // Fetch in byte-range chunks to avoid un-ranged stream throttling on media CDNs
            val chunkSize = 1024L * 1024L
            var offset = 0L
            var expectedTotal = stream.contentLength.takeIf { it > 0L }
            val knownStartTotal = expectedTotal
            if (knownStartTotal != null && knownStartTotal > MAX_DOWNLOAD_BYTES) {
                return@withContext Result.failure(IllegalStateException("File exceeds maximum download size"))
            }
            var lastNotifyMs = 0L
            tmp.outputStream().use { output ->
                val buf = ByteArray(32 * 1024)
                while (expectedTotal == null || offset < expectedTotal) {
                    val end = if (expectedTotal != null) minOf(offset + chunkSize - 1L, expectedTotal - 1L)
                    else offset + chunkSize - 1L
                    val req = Request.Builder()
                        .url(stream.url)
                        .apply {
                            if (stream.userAgent.isNotBlank()) header("User-Agent", stream.userAgent)
                        }
                        .header("Accept", "*/*")
                        .header("Range", "bytes=$offset-$end")
                        .get()
                        .build()
                    var chunkRead = 0L
                    httpClient.newCall(req).execute().use { resp ->
                        if (resp.code == 416 && offset > 0L) {
                            expectedTotal = offset
                            return@use
                        }
                        if (!resp.isSuccessful) {
                            return@withContext Result.failure(IllegalStateException("Download HTTP ${resp.code}"))
                        }
                        if (expectedTotal == null) {
                            val cr = resp.header("Content-Range")
                            val discovered = cr?.substringAfter('/', "")?.toLongOrNull()
                                ?.takeIf { it > 0L }
                                ?: resp.header("Content-Length")?.toLongOrNull()?.takeIf { it > 0L && resp.code == 200 }
                            expectedTotal = discovered
                            if (discovered != null && discovered > MAX_DOWNLOAD_BYTES) {
                                throw IllegalStateException("File exceeds maximum download size")
                            }
                        }
                        val body = resp.body ?: return@withContext Result.failure(IllegalStateException("Empty response"))
                        body.byteStream().use { input ->
                            while (true) {
                                val read = input.read(buf)
                                if (read <= 0) break
                                chunkRead += read
                                val curBytes = offset + chunkRead
                                if (curBytes > MAX_DOWNLOAD_BYTES) {
                                    throw IllegalStateException("File exceeds maximum download size")
                                }
                                output.write(buf, 0, read)
                                val now = System.currentTimeMillis()
                                if (onProgress != null && now - lastNotifyMs >= 250L) {
                                    lastNotifyMs = now
                                    onProgress(curBytes, expectedTotal ?: 0L)
                                }
                            }
                        }
                        if (resp.code == 200) {
                            expectedTotal = offset + chunkRead
                        }
                    }
                    offset += chunkRead
                    if (chunkRead <= 0L) break
                }
            }
            onProgress?.invoke(offset, expectedTotal ?: offset)
            if (offset <= 0L) {
                tmp.delete()
                return@withContext Result.failure(IllegalStateException("Downloaded file is empty"))
            }

            if (!tmp.renameTo(target)) {
                tmp.copyTo(target, overwrite = true)
                tmp.delete()
            }

            // Best-effort offline artwork save for clean offline UI
            var offlineThumbUrl = track.thumbnailUrl
            val artUrl = track.thumbnailUrl
            if (isSafeHttpsUrl(artUrl)) {
                val artTarget = artworkFile(context, track.videoId)
                if (artTarget != null) {
                    runCatching {
                        val artTmp = File(artTarget.parentFile, "${artTarget.name}.tmp")
                        val artReq = Request.Builder().url(artUrl!!).get().build()
                        httpClient.newCall(artReq).execute().use { resp ->
                            if (!resp.isSuccessful) return@runCatching
                            val body = resp.body ?: return@runCatching
                            var total = 0L
                            body.byteStream().use { input ->
                                artTmp.outputStream().use { output ->
                                    val buf = ByteArray(16 * 1024)
                                    while (true) {
                                        val read = input.read(buf)
                                        if (read <= 0) break
                                        total += read
                                        if (total > MAX_ARTWORK_BYTES) throw IllegalStateException("Artwork too large")
                                        output.write(buf, 0, read)
                                    }
                                }
                            }
                        }
                        if (artTmp.length() > 0L) {
                            if (!artTmp.renameTo(artTarget)) {
                                artTmp.copyTo(artTarget, overwrite = true)
                                artTmp.delete()
                            }
                            offlineThumbUrl = artTarget.toURI().toString()
                        } else {
                            artTmp.delete()
                        }
                    }
                }
            }

            val savedTrack = track.copy(thumbnailUrl = offlineThumbUrl ?: track.thumbnailUrl)
            synchronized(lock) {
                val next = listOf(savedTrack) + _downloads.value.filterNot { it.videoId == track.videoId }
                _downloads.value = next
                persistLocked(context, next)
            }
            Result.success(target)
        } catch (t: Throwable) {
            tmp.delete()
            Result.failure(t)
        } finally {
            _downloadingIds.value = _downloadingIds.value - track.videoId
        }
    }

    fun removeDownload(context: Context, videoId: String) {
        ensureLoaded(context)
        audioFile(context, videoId)?.delete()
        artworkFile(context, videoId)?.delete()
        synchronized(lock) {
            val next = _downloads.value.filterNot { it.videoId == videoId }
            _downloads.value = next
            persistLocked(context, next)
        }
    }

    fun clearAll(context: Context) {
        ensureLoaded(context)
        val dir = downloadsDir(context)
        dir.listFiles()?.forEach { it.delete() }
        synchronized(lock) {
            _downloads.value = emptyList()
            persistLocked(context, emptyList())
        }
    }

    suspend fun downloadAlbum(
        context: Context,
        albumTitle: String,
        tracks: List<TrackItem>,
        resolveStream: suspend (String) -> ResolvedStreamInfo?,
    ): Pair<Int, Int> = withContext(Dispatchers.IO) {
        ensureLoaded(context)
        val total = tracks.size
        if (total == 0) return@withContext 0 to 0
        val notifId = 3200 + (albumTitle.hashCode() and 0x3FF)
        var succeeded = 0
        var failed = 0
        tracks.forEachIndexed { idx, track ->
            val basePct = (idx * 100) / total
            if (isDownloaded(context, track.videoId)) {
                succeeded++
                ResonaNotifications.showDownloadProgress(
                    context,
                    notifId,
                    "Downloading $albumTitle",
                    "${idx + 1}/$total · ${track.title}",
                    ((idx + 1) * 100) / total,
                    indeterminate = false,
                )
                return@forEachIndexed
            }
            val stream = resolveStream(track.videoId)
            if (stream == null) {
                failed++
                return@forEachIndexed
            }
            val result = downloadTrack(context, track, stream) { done, len ->
                val trackPct = if (len > 0L) (done * 100L / len).toInt().coerceIn(0, 100) else 0
                val overall = (basePct + (trackPct / total)).coerceIn(0, 99)
                ResonaNotifications.showDownloadProgress(
                    context,
                    notifId,
                    "Downloading $albumTitle",
                    "${idx + 1}/$total · ${track.title} ($overall%)",
                    overall,
                    indeterminate = false,
                )
            }
            if (result.isSuccess) succeeded++ else failed++
        }
        val ok = failed == 0
        val summary = if (ok) {
            "$succeeded song${if (succeeded == 1) "" else "s"} saved offline"
        } else {
            "$succeeded saved, $failed failed"
        }
        ResonaNotifications.showDownloadComplete(
            context,
            notifId,
            if (ok) "Album downloaded: $albumTitle" else "Album download partial: $albumTitle",
            summary,
            success = ok,
        )
        succeeded to failed
    }
}
