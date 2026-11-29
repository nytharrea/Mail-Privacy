package net.mailx.android.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ClipData
import android.content.ClipboardManager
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
import net.mailx.android.core.uniffi.uniffiReadQuickWidgetState
import net.mailx.android.core.uniffi.uniffiRunQuickAliasWorkflow
import net.mailx.android.ui.MainActivity

class QuickAliasWidgetProvider : AppWidgetProvider() {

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
        val action = intent.action ?: return
        if (action != ACTION_CREATE_ALIAS && action != ACTION_COPY_LAST) return
        val activeIds = AppWidgetManager.getInstance(context)
            .getAppWidgetIds(ComponentName(context, QuickAliasWidgetProvider::class.java))
        val targetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        if (activeIds.isEmpty() || targetId !in activeIds) return
        when (action) {
            ACTION_CREATE_ALIAS -> runAsyncAction(context, create = true)
            ACTION_COPY_LAST -> runAsyncAction(context, create = false)
        }
    }

    private fun runAsyncAction(context: Context, create: Boolean) {
        val pending = goAsync()
        val appContext = context.applicationContext
        val mainHandler = Handler(Looper.getMainLooper())
        widgetScope.launch {
            try {
                val port = AndroidSecureStoreAdapter(SecurePrefsManager(appContext))
                if (create) {
                    val outcome = uniffiRunQuickAliasWorkflow(port, "", "Widget")
                    if (outcome.ok && outcome.aliasName.isNotBlank()) {
                        saveLastAlias(appContext, outcome.aliasName)
                        mainHandler.post {
                            copyAlias(appContext, outcome.aliasName, outcome.message)
                            MailxWidgetUpdater.updateAll(appContext)
                        }
                    } else {
                        mainHandler.post { Toast.makeText(appContext, outcome.message, Toast.LENGTH_SHORT).show() }
                    }
                } else {
                    val state = uniffiReadQuickWidgetState(port, loadLastAliasHint(appContext))
                    mainHandler.post {
                        when {
                            !state.configured -> Toast.makeText(appContext, "Please sign in to Mailx first", Toast.LENGTH_SHORT).show()
                            state.lastAlias.isBlank() -> Toast.makeText(appContext, "Create an alias first", Toast.LENGTH_SHORT).show()
                            else -> copyAlias(appContext, state.lastAlias, "Copied: ${state.lastAlias}")
                        }
                    }
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Throwable) {
                mainHandler.post {
                    Toast.makeText(appContext, "Could not access Mailx storage or connection", Toast.LENGTH_SHORT).show()
                }
            } finally {
                pending.finish()
            }
        }
    }

    companion object {
        private const val ACTION_CREATE_ALIAS = "net.mailx.android.widget.ACTION_CREATE_ALIAS"
        private const val ACTION_COPY_LAST = "net.mailx.android.widget.ACTION_COPY_LAST"
        private const val WIDGET_PREFS = "mailx_widget_state"
        private const val KEY_LAST_ALIAS = "last_created_alias"
        private val widgetScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

        private fun copyAlias(context: Context, alias: String, toast: String) {
            val cb = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
            cb.setPrimaryClip(ClipData.newPlainText("Mailx Alias", alias))
            Toast.makeText(context, toast, Toast.LENGTH_SHORT).show()
        }

        private fun saveLastAlias(context: Context, alias: String) {
            context.getSharedPreferences(WIDGET_PREFS, Context.MODE_PRIVATE)
                .edit().putString(KEY_LAST_ALIAS, alias).apply()
        }

        private fun loadLastAliasHint(context: Context): String =
            context.getSharedPreferences(WIDGET_PREFS, Context.MODE_PRIVATE)
                .getString(KEY_LAST_ALIAS, "").orEmpty()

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
            val state = uniffiReadQuickWidgetState(port, loadLastAliasHint(context))
            val openPending = PendingIntent.getActivity(
                context,
                100,
                Intent(context, MainActivity::class.java).apply {
                    flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP
                },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )
            val primaryWidgetId = appWidgetIds.firstOrNull() ?: AppWidgetManager.INVALID_APPWIDGET_ID
            fun broadcastPending(code: Int, action: String) = PendingIntent.getBroadcast(
                context,
                code,
                Intent(context, QuickAliasWidgetProvider::class.java).apply {
                    this.action = action
                    component = ComponentName(context, QuickAliasWidgetProvider::class.java)
                    putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, primaryWidgetId)
                },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )

            val createPending = broadcastPending(101, ACTION_CREATE_ALIAS)
            val copyPending = broadcastPending(102, ACTION_COPY_LAST)

            for (appWidgetId in appWidgetIds) {
                val views = RemoteViews(context.packageName, R.layout.widget_quick_alias).apply {
                    setTextViewText(R.id.widget_quick_title, state.title)
                    setTextViewText(R.id.widget_quick_subtitle, state.subtitle)
                    setOnClickPendingIntent(R.id.widget_quick_root, openPending)
                    setOnClickPendingIntent(R.id.widget_quick_create_btn, createPending)
                    setOnClickPendingIntent(R.id.widget_quick_copy_btn, copyPending)
                }
                appWidgetManager.updateAppWidget(appWidgetId, views)
            }
        }
    }
}
