package com.resona.music.player

import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import com.resona.music.MainActivity
import com.resona.music.R

object ResonaNotifications {
    private const val DOWNLOAD_CHANNEL_ID = "resona_downloads"
    private const val UPDATE_CHANNEL_ID = "resona_updates"
    const val UPDATE_NOTIF_ID = 4901

    private fun canNotify(context: Context): Boolean {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            if (ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS)
                != PackageManager.PERMISSION_GRANTED
            ) {
                return false
            }
        }
        return NotificationManagerCompat.from(context).areNotificationsEnabled()
    }

    private fun ensureChannels(context: Context) {
        val mgr = context.getSystemService(Context.NOTIFICATION_SERVICE) as? NotificationManager ?: return
        if (mgr.getNotificationChannel(DOWNLOAD_CHANNEL_ID) == null) {
            mgr.createNotificationChannel(
                NotificationChannel(
                    DOWNLOAD_CHANNEL_ID,
                    "Downloads",
                    NotificationManager.IMPORTANCE_LOW,
                ).apply {
                    description = "Track and album offline download progress"
                    setShowBadge(false)
                },
            )
        }
        if (mgr.getNotificationChannel(UPDATE_CHANNEL_ID) == null) {
            mgr.createNotificationChannel(
                NotificationChannel(
                    UPDATE_CHANNEL_ID,
                    "App Updates",
                    NotificationManager.IMPORTANCE_DEFAULT,
                ).apply {
                    description = "Resona release update status"
                },
            )
        }
    }

    private fun mainPendingIntent(context: Context, reqCode: Int): PendingIntent {
        val intent = Intent(context, MainActivity::class.java).apply {
            flags = Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP
        }
        return PendingIntent.getActivity(
            context,
            reqCode,
            intent,
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
    }

    fun showDownloadProgress(
        context: Context,
        notifId: Int,
        title: String,
        subtitle: String,
        progressPct: Int,
        indeterminate: Boolean,
    ) {
        if (!canNotify(context)) return
        ensureChannels(context)
        val notif = NotificationCompat.Builder(context, DOWNLOAD_CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_resona_wave)
            .setContentTitle(title)
            .setContentText(subtitle)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setContentIntent(mainPendingIntent(context, notifId))
            .setProgress(100, progressPct.coerceIn(0, 100), indeterminate)
            .build()
        runCatching { NotificationManagerCompat.from(context).notify(notifId, notif) }
    }

    fun showDownloadComplete(
        context: Context,
        notifId: Int,
        title: String,
        subtitle: String,
        success: Boolean,
    ) {
        if (!canNotify(context)) return
        ensureChannels(context)
        val notif = NotificationCompat.Builder(context, DOWNLOAD_CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_resona_wave)
            .setContentTitle(title)
            .setContentText(subtitle)
            .setAutoCancel(true)
            .setOngoing(false)
            .setContentIntent(mainPendingIntent(context, notifId))
            .setPriority(if (success) NotificationCompat.PRIORITY_LOW else NotificationCompat.PRIORITY_DEFAULT)
            .build()
        runCatching { NotificationManagerCompat.from(context).notify(notifId, notif) }
    }

    fun showUpdateProgress(
        context: Context,
        version: String,
        progressPct: Int,
        subtitle: String,
        indeterminate: Boolean = false,
    ) {
        if (!canNotify(context)) return
        ensureChannels(context)
        val notif = NotificationCompat.Builder(context, UPDATE_CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_resona_wave)
            .setContentTitle("Downloading Resona v$version")
            .setContentText(subtitle)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setContentIntent(mainPendingIntent(context, UPDATE_NOTIF_ID))
            .setProgress(100, progressPct.coerceIn(0, 100), indeterminate)
            .build()
        runCatching { NotificationManagerCompat.from(context).notify(UPDATE_NOTIF_ID, notif) }
    }

    fun showUpdateReady(
        context: Context,
        version: String,
        body: String,
    ) {
        if (!canNotify(context)) return
        ensureChannels(context)
        val notif = NotificationCompat.Builder(context, UPDATE_CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_resona_wave)
            .setContentTitle("Resona v$version ready")
            .setContentText(body)
            .setAutoCancel(true)
            .setOngoing(false)
            .setContentIntent(mainPendingIntent(context, UPDATE_NOTIF_ID))
            .build()
        runCatching { NotificationManagerCompat.from(context).notify(UPDATE_NOTIF_ID, notif) }
    }

    fun showUpdateAvailable(
        context: Context,
        version: String,
    ) {
        if (!canNotify(context)) return
        ensureChannels(context)
        val notif = NotificationCompat.Builder(context, UPDATE_CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_resona_wave)
            .setContentTitle("Update available: v$version")
            .setContentText("Open Settings to download and install.")
            .setAutoCancel(true)
            .setContentIntent(mainPendingIntent(context, UPDATE_NOTIF_ID))
            .build()
        runCatching { NotificationManagerCompat.from(context).notify(UPDATE_NOTIF_ID, notif) }
    }
}
