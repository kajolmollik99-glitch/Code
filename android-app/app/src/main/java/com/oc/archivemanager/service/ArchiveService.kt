package com.oc.archivemanager.service

import android.app.Notification
import android.app.PendingIntent
import android.app.Service
import android.content.Intent
import android.os.IBinder
import androidx.core.app.NotificationCompat
import androidx.core.app.NotificationManagerCompat
import com.oc.archivemanager.R
import com.oc.archivemanager.ui.MainActivity

class ArchiveService : Service() {
    private val NOTIFICATION_ID = 1001
    private val CHANNEL_ID = "archive_jobs"

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        val action = intent?.action ?: return START_NOT_STICKY
        when (action) {
            ACTION_CANCEL -> cancelJob()
            else -> startForegroundIfNeeded(intent)
        }
        return START_NOT_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    private fun startForegroundIfNeeded(intent: Intent?) {
        val progress = intent?.getIntExtra(EXTRA_PROGRESS, 0) ?: 0
        val speed = intent?.getStringExtra(EXTRA_SPEED) ?: "0 MB/s"
        val eta = intent?.getStringExtra(EXTRA_ETA) ?: "--"
        val notification = buildNotification(progress, speed, eta)
        startForeground(NOTIFICATION_ID, notification)
    }

    private fun buildNotification(progress: Int, speed: String, eta: String): Notification {
        val cancelIntent = Intent(this, ArchiveService::class.java).apply { action = ACTION_CANCEL }
        val cancelPending = PendingIntent.getService(this, 0, cancelIntent, PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_ONE_SHOT)
        val openIntent = Intent(this, MainActivity::class.java).apply { flags = Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_SINGLE_TOP }
        val openPending = PendingIntent.getActivity(this, 0, openIntent, PendingIntent.FLAG_IMMUTABLE)

        return NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_launcher_foreground)
            .setContentTitle("Archive job")
            .setContentText("$speed · ETA $eta")
            .setProgress(100, progress.coerceIn(0, 100), progress < 100)
            .addAction(NotificationCompat.Action(0, "Cancel", cancelPending))
            .setContentIntent(openPending)
            .setOngoing(true)
            .build()
    }

    fun updateNotification(progress: Int, speed: String, eta: String) {
        val nm = NotificationManagerCompat.from(this)
        nm.notify(NOTIFICATION_ID, buildNotification(progress, speed, eta))
    }

    fun stop() {
        stopForeground(true)
        stopSelf()
    }

    private fun cancelJob() {
        // Cancellation is cooperative in Rust; signal via the shared engine from the ViewModel.
        stop()
    }

    companion object {
        const val ACTION_CANCEL = "com.oc.archivemanager.action.CANCEL"
        const val EXTRA_PROGRESS = "progress"
        const val EXTRA_SPEED = "speed"
        const val EXTRA_ETA = "eta"
    }
}
