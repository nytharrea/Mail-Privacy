package dev.nythe.app.widget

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
import dev.nythe.app.R
import dev.nythe.app.core.AndroidSecureStoreAdapter
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.uniffiReadPrivacyStatsWidget
import dev.nythe.app.core.uniffi.uniffiRunRefreshStatsWidgetWorkflow
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

class PrivacyStatsWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
        val pending = goAsync(); val appContext = context.applicationContext
        widgetScope.launch {
            try { updateWidgetsDurable(appContext, appWidgetManager, appWidgetIds) }
            catch (e: CancellationException) { throw e } catch (_: Throwable) {}
            finally { pending.finish() }
        }
    }

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        if (intent.action != ACTION_REFRESH_STATS) return
        val pending = goAsync(); val appContext = context.applicationContext; val main = Handler(Looper.getMainLooper())
        widgetScope.launch {
            try {
                val outcome = uniffiRunRefreshStatsWidgetWorkflow(AndroidSecureStoreAdapter(SecurePrefsManager(appContext)))
                main.post {
                    if (outcome.ok) NytheWidgetUpdater.updateAll(appContext)
                    Toast.makeText(appContext, outcome.message, Toast.LENGTH_SHORT).show()
                }
            } catch (e: CancellationException) { throw e }
            catch (_: Throwable) { main.post { Toast.makeText(appContext, "Could not refresh Nythe stats", Toast.LENGTH_SHORT).show() } }
            finally { pending.finish() }
        }
    }

    companion object {
        private const val ACTION_REFRESH_STATS = "dev.nythe.app.widget.ACTION_REFRESH_STATS"
        private val widgetScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

        fun updateWidgets(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
            val appContext = context.applicationContext
            widgetScope.launch { try { updateWidgetsDurable(appContext, appWidgetManager, appWidgetIds) } catch (e: CancellationException) { throw e } catch (_: Throwable) {} }
        }

        internal suspend fun updateWidgetsDurable(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
            val stats = uniffiReadPrivacyStatsWidget(AndroidSecureStoreAdapter(SecurePrefsManager(context)))
            val openPending = NytheWidgetUpdater.openMainPendingIntent(context, 200)
            val refreshPending = PendingIntent.getBroadcast(
                context, 201,
                Intent(context, PrivacyStatsWidgetProvider::class.java).apply { action = ACTION_REFRESH_STATS; component = ComponentName(context, PrivacyStatsWidgetProvider::class.java) },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )
            for (id in appWidgetIds) {
                appWidgetManager.updateAppWidget(id, RemoteViews(context.packageName, R.layout.widget_privacy_stats).apply {
                    setTextViewText(R.id.widget_stats_domain, stats.domainLabel)
                    setTextViewText(R.id.widget_stats_aliases_summary, stats.summaryLabel)
                    setTextViewText(R.id.widget_stats_forwards, stats.forwards.toString())
                    setTextViewText(R.id.widget_stats_blocks, stats.blocks.toString())
                    setTextViewText(R.id.widget_stats_replies, stats.replies.toString())
                    setTextViewText(R.id.widget_stats_sends, stats.sends.toString())
                    setOnClickPendingIntent(R.id.widget_stats_root, openPending)
                    setOnClickPendingIntent(R.id.widget_stats_refresh_btn, refreshPending)
                })
            }
        }
    }
}
