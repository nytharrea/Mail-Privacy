package net.mailx.android.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.os.Handler
import android.os.Looper
import android.widget.RemoteViews
import android.widget.Toast
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch
import net.mailx.android.R
import net.mailx.android.core.AndroidSecureStoreAdapter
import net.mailx.android.core.SecurePrefsManager
import net.mailx.android.core.uniffi.uniffiReadPrivacyStatsWidget
import net.mailx.android.core.uniffi.uniffiRunRefreshStatsWidgetWorkflow
import net.mailx.android.ui.MainActivity

class PrivacyStatsWidgetProvider : AppWidgetProvider() {

    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        val pending = goAsync()
        val appContext = context.applicationContext
        widgetScope.launch {
            try {
                updateWidgetsDurable(appContext, appWidgetManager, appWidgetIds)
            } catch (e: CancellationException) {
                throw e
            } catch (_: Throwable) {
            } finally {
                pending.finish()
            }
        }
    }

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        if (intent.action == ACTION_REFRESH_STATS) {
            val pending = goAsync()
            val appContext = context.applicationContext
            val mainHandler = Handler(Looper.getMainLooper())
            widgetScope.launch {
                try {
                    val port = AndroidSecureStoreAdapter(SecurePrefsManager(appContext))
                    val outcome = uniffiRunRefreshStatsWidgetWorkflow(port)
                    mainHandler.post {
                        if (outcome.ok) MailxWidgetUpdater.updateAll(appContext)
                        Toast.makeText(appContext, outcome.message, Toast.LENGTH_SHORT).show()
                    }
                } catch (e: CancellationException) {
                    throw e
                } catch (_: Throwable) {
                    mainHandler.post {
                        Toast.makeText(appContext, "Could not refresh Mailx stats", Toast.LENGTH_SHORT).show()
                    }
                } finally {
                    pending.finish()
                }
            }
        }
    }

    companion object {
        private const val ACTION_REFRESH_STATS = "net.mailx.android.widget.ACTION_REFRESH_STATS"
        private val widgetScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

        fun updateWidgets(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
            val appContext = context.applicationContext
            widgetScope.launch {
                try {
                    updateWidgetsDurable(appContext, appWidgetManager, appWidgetIds)
                } catch (e: CancellationException) {
                    throw e
                } catch (_: Throwable) {
                }
            }
        }

        internal suspend fun updateWidgetsDurable(
            context: Context,
            appWidgetManager: AppWidgetManager,
            appWidgetIds: IntArray
        ) {
            val port = AndroidSecureStoreAdapter(SecurePrefsManager(context))
            val stats = uniffiReadPrivacyStatsWidget(port)
            val openPending = PendingIntent.getActivity(
                context,
                200,
                Intent(context, MainActivity::class.java).apply {
                    flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
                },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )
            val refreshPending = PendingIntent.getBroadcast(
                context,
                201,
                Intent(context, PrivacyStatsWidgetProvider::class.java).apply {
                    action = ACTION_REFRESH_STATS
                    component = ComponentName(context, PrivacyStatsWidgetProvider::class.java)
                },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )

            for (appWidgetId in appWidgetIds) {
                val views = RemoteViews(context.packageName, R.layout.widget_privacy_stats).apply {
                    setTextViewText(R.id.widget_stats_domain, stats.domainLabel)
                    setTextViewText(R.id.widget_stats_aliases_summary, stats.summaryLabel)
                    setTextViewText(R.id.widget_stats_forwards, stats.forwards.toString())
                    setTextViewText(R.id.widget_stats_blocks, stats.blocks.toString())
                    setTextViewText(R.id.widget_stats_replies, stats.replies.toString())
                    setTextViewText(R.id.widget_stats_sends, stats.sends.toString())
                    setOnClickPendingIntent(R.id.widget_stats_root, openPending)
                    setOnClickPendingIntent(R.id.widget_stats_refresh_btn, refreshPending)
                }
                appWidgetManager.updateAppWidget(appWidgetId, views)
            }
        }
    }
}
