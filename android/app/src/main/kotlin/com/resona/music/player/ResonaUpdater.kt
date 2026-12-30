package com.resona.music.player

import android.content.Context
import android.content.Intent
import android.net.Uri
import androidx.core.content.FileProvider
import com.resona.music.BuildConfig
import com.resona.music.data.sortIpv6First
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.withContext
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.contentOrNull
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import okhttp3.Dns
import okhttp3.OkHttpClient
import okhttp3.Request
import java.io.File
import java.net.InetAddress
import java.net.URI
import java.security.MessageDigest
import java.util.concurrent.TimeUnit

data class ReleaseUpdateInfo(
    val version: String,
    val tagName: String,
    val assetName: String,
    val downloadUrl: String,
    val checksumUrl: String?,
    val notes: String,
)

sealed class UpdateState {
    data object Idle : UpdateState()
    data object Checking : UpdateState()
    data class Available(val info: ReleaseUpdateInfo) : UpdateState()
    data class Downloading(
        val info: ReleaseUpdateInfo,
        val percent: Int,
        val downloadedBytes: Long,
        val totalBytes: Long,
    ) : UpdateState()
    data class ReadyToInstall(val info: ReleaseUpdateInfo, val apkFile: File) : UpdateState()
    data class Error(val message: String) : UpdateState()
}

private val ALLOWED_UPDATE_HOSTS = setOf(
    "api.github.com",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
)
private const val MAX_APK_BYTES = 200L * 1024L * 1024L

fun isNewerSemver(remote: String, local: String): Boolean {
    fun parse(v: String): List<Int> = v.trim()
        .removePrefix("v")
        .removePrefix("V")
        .substringBefore("-")
        .substringBefore("+")
        .split(".")
        .map { it.toIntOrNull() ?: 0 }
    val r = parse(remote)
    val l = parse(local)
    val maxLen = maxOf(r.size, l.size)
    for (i in 0 until maxLen) {
        val rv = r.getOrElse(i) { 0 }
        val lv = l.getOrElse(i) { 0 }
        if (rv != lv) return rv > lv
    }
    return false
}

fun isAllowedUpdateUrl(raw: String?): Boolean {
    val clean = raw?.trim().orEmpty()
    if (!clean.startsWith("https://", ignoreCase = true) || clean.contains('\r') || clean.contains('\n')) {
        return false
    }
    val host = runCatching { URI(clean).host?.lowercase().orEmpty() }.getOrDefault("")
    return host in ALLOWED_UPDATE_HOSTS
}

/**
 * Release-only GitHub Releases updater for Resona Android.
 * Automatically stays inert on debug/dev builds so local emulator builds never fetch main releases.
 */
object ResonaUpdater {
    private const val RELEASES_API = "https://api.github.com/repos/ALPHAX28/Resona/releases/latest"
    private val json = Json { ignoreUnknownKeys = true }
    private val httpClient = OkHttpClient.Builder()
        .dns(object : Dns {
            override fun lookup(hostname: String): List<InetAddress> =
                sortIpv6First(Dns.SYSTEM.lookup(hostname))
        })
        .connectTimeout(10, TimeUnit.SECONDS)
        .readTimeout(45, TimeUnit.SECONDS)
        .followRedirects(true)
        .build()

    val isReleaseBuild: Boolean = !BuildConfig.DEBUG

    private val _state = MutableStateFlow<UpdateState>(UpdateState.Idle)
    val state: StateFlow<UpdateState> = _state.asStateFlow()

    private val _promptDialog = MutableStateFlow(false)
    val promptDialog: StateFlow<Boolean> = _promptDialog.asStateFlow()

    fun dismissPrompt() {
        _promptDialog.value = false
    }

    fun requestPromptIfReady() {
        if (_state.value is UpdateState.ReadyToInstall) {
            _promptDialog.value = true
        }
    }

    private fun updatesDir(context: Context): File =
        File(context.applicationContext.cacheDir, "updates").apply { mkdirs() }

    suspend fun checkForUpdate(
        context: Context,
        autoUpdateEnabled: Boolean,
        isPlaybackActive: Boolean,
        manualCheck: Boolean = false,
    ) = withContext(Dispatchers.IO) {
        if (!isReleaseBuild && !manualCheck) return@withContext
        if (!isReleaseBuild) {
            _state.value = UpdateState.Idle
            return@withContext
        }
        if (_state.value is UpdateState.Downloading || _state.value is UpdateState.Checking) return@withContext
        _state.value = UpdateState.Checking

        val latest = fetchLatestRelease()
        if (latest == null) {
            _state.value = UpdateState.Idle
            return@withContext
        }
        if (!isNewerSemver(latest.version, BuildConfig.VERSION_NAME)) {
            _state.value = UpdateState.Idle
            return@withContext
        }

        // Reuse already downloaded APK if present
        val existingApk = File(updatesDir(context), latest.assetName)
        if (existingApk.isFile && existingApk.length() > 100_000L) {
            _state.value = UpdateState.ReadyToInstall(latest, existingApk)
            ResonaNotifications.showUpdateReady(context, latest.version, "Tap to install update.")
            _promptDialog.value = true
            return@withContext
        }

        _state.value = UpdateState.Available(latest)
        if (autoUpdateEnabled) {
            downloadUpdate(context, latest, autoInstallWhenIdle = true, isPlaybackActive = isPlaybackActive)
        } else {
            ResonaNotifications.showUpdateAvailable(context, latest.version)
        }
    }

    private fun fetchLatestRelease(): ReleaseUpdateInfo? = runCatching {
        val req = Request.Builder()
            .url(RELEASES_API)
            .header("Accept", "application/vnd.github+json")
            .header("User-Agent", "ResonaAndroid/${BuildConfig.VERSION_NAME}")
            .get()
            .build()
        httpClient.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) return@runCatching null
            val obj = json.parseToJsonElement(resp.body?.string().orEmpty()).jsonObject
            val tag = obj["tag_name"]?.jsonPrimitive?.contentOrNull?.trim().orEmpty()
            val version = tag.removePrefix("v").removePrefix("V").trim()
            if (version.isBlank()) return@runCatching null
            val notes = obj["body"]?.jsonPrimitive?.contentOrNull.orEmpty().trim()
            val assets = obj["assets"]?.jsonArray ?: return@runCatching null

            var apkName: String? = null
            var apkUrl: String? = null
            var sumsUrl: String? = null
            for (el in assets) {
                val a = el.jsonObject
                val name = a["name"]?.jsonPrimitive?.contentOrNull.orEmpty()
                val url = a["browser_download_url"]?.jsonPrimitive?.contentOrNull.orEmpty()
                if (name.endsWith("-release.apk", ignoreCase = true) && isAllowedUpdateUrl(url)) {
                    apkName = name
                    apkUrl = url
                } else if (name.equals("SHA256SUMS.txt", ignoreCase = true) && isAllowedUpdateUrl(url)) {
                    sumsUrl = url
                }
            }
            if (apkName == null || apkUrl == null) return@runCatching null
            ReleaseUpdateInfo(
                version = version,
                tagName = tag,
                assetName = apkName,
                downloadUrl = apkUrl,
                checksumUrl = sumsUrl,
                notes = notes,
            )
        }
    }.getOrNull()

    suspend fun downloadUpdate(
        context: Context,
        info: ReleaseUpdateInfo,
        autoInstallWhenIdle: Boolean = false,
        isPlaybackActive: Boolean = false,
    ): Result<File> = withContext(Dispatchers.IO) {
        if (!isAllowedUpdateUrl(info.downloadUrl)) {
            val err = IllegalArgumentException("Untrusted update URL")
            _state.value = UpdateState.Error("Untrusted update source")
            return@withContext Result.failure(err)
        }
        val dir = updatesDir(context)
        val safeName = info.assetName.replace(Regex("[^A-Za-z0-9._-]"), "_")
        val target = File(dir, safeName).canonicalFile
        if (target.parentFile != dir.canonicalFile) {
            return@withContext Result.failure(IllegalArgumentException("Invalid target path"))
        }
        val tmp = File(dir, "$safeName.tmp")
        _state.value = UpdateState.Downloading(info, 0, 0L, 0L)
        ResonaNotifications.showUpdateProgress(context, info.version, 0, "Starting download...", indeterminate = true)

        try {
            val req = Request.Builder()
                .url(info.downloadUrl)
                .header("User-Agent", "ResonaAndroid/${BuildConfig.VERSION_NAME}")
                .get()
                .build()
            var lastNotifyMs = 0L
            var downloaded = 0L
            var total = 0L
            httpClient.newCall(req).execute().use { resp ->
                if (!resp.isSuccessful) {
                    throw IllegalStateException("Download HTTP ${resp.code}")
                }
                if (!isAllowedUpdateUrl(resp.request.url.toString())) {
                    throw IllegalStateException("Untrusted redirect host")
                }
                val body = resp.body ?: throw IllegalStateException("Empty response")
                total = body.contentLength().coerceAtLeast(0L)
                if (total > MAX_APK_BYTES) throw IllegalStateException("Update file too large")
                body.byteStream().use { input ->
                    tmp.outputStream().use { out ->
                        val buf = ByteArray(32 * 1024)
                        while (true) {
                            val read = input.read(buf)
                            if (read <= 0) break
                            downloaded += read
                            if (downloaded > MAX_APK_BYTES) throw IllegalStateException("Update file too large")
                            out.write(buf, 0, read)
                            val now = System.currentTimeMillis()
                            if (now - lastNotifyMs >= 250L) {
                                lastNotifyMs = now
                                val pct = if (total > 0L) ((downloaded * 100L) / total).toInt().coerceIn(0, 100) else 0
                                val label = if (total > 0L) {
                                    "${"%.1f".format(downloaded / 1048576f)} / ${"%.1f".format(total / 1048576f)} MB ($pct%)"
                                } else {
                                    "${"%.1f".format(downloaded / 1048576f)} MB"
                                }
                                _state.value = UpdateState.Downloading(info, pct, downloaded, total)
                                ResonaNotifications.showUpdateProgress(context, info.version, pct, label, indeterminate = total <= 0L)
                            }
                        }
                    }
                }
            }

            // Optional SHA-256 verification against SHA256SUMS.txt
            if (info.checksumUrl != null && isAllowedUpdateUrl(info.checksumUrl)) {
                val expectedHash = fetchExpectedSha256(info.checksumUrl, info.assetName)
                if (expectedHash != null) {
                    val actualHash = sha256Hex(tmp)
                    if (!actualHash.equals(expectedHash, ignoreCase = true)) {
                        tmp.delete()
                        throw IllegalStateException("Checksum mismatch")
                    }
                }
            }

            if (!tmp.renameTo(target)) {
                tmp.copyTo(target, overwrite = true)
                tmp.delete()
            }
            _state.value = UpdateState.ReadyToInstall(info, target)
            ResonaNotifications.showUpdateReady(context, info.version, "Download complete. Tap to install.")
            if (autoInstallWhenIdle && !isPlaybackActive) {
                launchInstaller(context, target)
            } else {
                _promptDialog.value = true
            }
            Result.success(target)
        } catch (t: Throwable) {
            tmp.delete()
            _state.value = UpdateState.Error(t.message ?: "Update failed")
            ResonaNotifications.showDownloadComplete(
                context,
                ResonaNotifications.UPDATE_NOTIF_ID,
                "Update download failed",
                t.message ?: "Check connection and try again.",
                success = false,
            )
            Result.failure(t)
        }
    }

    fun launchInstaller(context: Context, apkFile: File): Boolean = runCatching {
        val uri: Uri = FileProvider.getUriForFile(
            context,
            "${context.packageName}.fileprovider",
            apkFile,
        )
        val intent = Intent(Intent.ACTION_VIEW).apply {
            setDataAndType(uri, "application/vnd.android.package-archive")
            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_ACTIVITY_NEW_TASK)
        }
        context.startActivity(intent)
        true
    }.getOrDefault(false)

    private fun fetchExpectedSha256(sumsUrl: String, assetName: String): String? = runCatching {
        val req = Request.Builder().url(sumsUrl).get().build()
        httpClient.newCall(req).execute().use { resp ->
            if (!resp.isSuccessful) return@runCatching null
            resp.body?.string().orEmpty()
                .lineSequence()
                .map { it.trim() }
                .firstOrNull { it.endsWith(assetName) }
                ?.substringBefore(' ')
                ?.trim()
                ?.takeIf { it.length == 64 }
        }
    }.getOrNull()

    private fun sha256Hex(file: File): String {
        val md = MessageDigest.getInstance("SHA-256")
        file.inputStream().use { input ->
            val buf = ByteArray(32 * 1024)
            while (true) {
                val n = input.read(buf)
                if (n <= 0) break
                md.update(buf, 0, n)
            }
        }
        return md.digest().joinToString("") { "%02x".format(it) }
    }
}
