package net.mailx.android.service

import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.core.app.NotificationCompat
import androidx.work.CoroutineWorker
import androidx.work.ExistingPeriodicWorkPolicy
import androidx.work.PeriodicWorkRequestBuilder
import androidx.work.WorkManager
import androidx.work.WorkerParameters
import net.mailx.android.R
import net.mailx.android.core.AndroidSecureStoreAdapter
import net.mailx.android.core.SecurePrefsManager
import net.mailx.android.core.uniffi.AliasWatchPollStatusRecord
import net.mailx.android.core.uniffi.uniffiRunAliasWatchPoll
import net.mailx.android.ui.MainActivity
import java.util.concurrent.TimeUnit

/** Thin WorkManager scheduler delegating alias watch pagination, diffing, and baseline storage to Rust. */
class AliasWatchWorker(
    appContext: Context,
    params: WorkerParameters
) : CoroutineWorker(appContext, params) {

    override suspend fun doWork(): Result {
        val outcome = runCatching {
            val port = AndroidSecureStoreAdapter(SecurePrefsManager(applicationContext))
            uniffiRunAliasWatchPoll(port)
        }.getOrElse { return Result.retry() }

        outcome.notifications.forEach { n ->
            postAliasNotification(n.aliasId, n.aliasEmail, n.newForwards.toInt())
        }
        return when (outcome.status) {
            AliasWatchPollStatusRecord.SUCCESS -> Result.success()
            AliasWatchPollStatusRecord.RETRY -> Result.retry()
            AliasWatchPollStatusRecord.AUTH_FAILED -> Result.failure()
        }
    }

    private fun postAliasNotification(aliasId: String, email: String, count: Int) {
        if (aliasId.isBlank() || count <= 0) return
        val manager = applicationContext.getSystemService(Context.NOTIFICATION_SERVICE) as NotificationManager
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            manager.createNotificationChannel(
                NotificationChannel(CHANNEL_ID, "Alias activity", NotificationManager.IMPORTANCE_DEFAULT).apply {
                    description = "Notifications when watched aliases receive forwarded messages"
                }
            )
        }
        val openPending = PendingIntent.getActivity(
            applicationContext,
            aliasId.hashCode(),
            Intent(applicationContext, MainActivity::class.java).apply {
                flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
                putExtra(EXTRA_WATCHED_ALIAS_ID, aliasId)
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val stopPending = PendingIntent.getBroadcast(
            applicationContext,
            aliasId.hashCode() xor 0x4D41,
            Intent(applicationContext, StopAliasWatchReceiver::class.java).apply {
                action = StopAliasWatchReceiver.ACTION_STOP_WATCHING
                putExtra(StopAliasWatchReceiver.EXTRA_ALIAS_ID, aliasId)
            },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )
        val text = if (email.isBlank()) "$count new forwarded message(s)" else "$count new forwarded message(s) for $email"
        val notification = NotificationCompat.Builder(applicationContext, CHANNEL_ID)
            .addAction(0, "Stop watching", stopPending)
            .setSmallIcon(R.drawable.ic_stat_mailx)
            .setContentTitle("Watched alias activity")
            .setContentText(text)
            .setStyle(NotificationCompat.BigTextStyle().bigText(text))
            .setContentIntent(openPending)
            .setAutoCancel(true)
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .build()
        runCatching { manager.notify(aliasId.hashCode(), notification) }
    }

    companion object {
        const val EXTRA_WATCHED_ALIAS_ID = "watched_alias_id"
        private const val CHANNEL_ID = "mailx_alias_watch"
        private const val UNIQUE_WORK = "mailx_alias_watch"

        fun schedule(context: Context, enabled: Boolean) {
            val work = WorkManager.getInstance(context.applicationContext)
            if (!enabled) {
                work.cancelUniqueWork(UNIQUE_WORK)
                return
            }
            val request = PeriodicWorkRequestBuilder<AliasWatchWorker>(15, TimeUnit.MINUTES).build()
            work.enqueueUniquePeriodicWork(UNIQUE_WORK, ExistingPeriodicWorkPolicy.UPDATE, request)
        }
    }
}
