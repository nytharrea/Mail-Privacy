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
import dev.nythe.app.core.uniffi.uniffiReadQuickWidgetState
import dev.nythe.app.core.uniffi.uniffiRunQuickAliasWorkflow
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.launch

class QuickAliasWidgetProvider : AppWidgetProvider() {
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
        val action = intent.action ?: return
        if (action != ACTION_CREATE_ALIAS && action != ACTION_COPY_LAST) return
        val activeIds = AppWidgetManager.getInstance(context).getAppWidgetIds(ComponentName(context, QuickAliasWidgetProvider::class.java))
        val targetId = intent.getIntExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, AppWidgetManager.INVALID_APPWIDGET_ID)
        if (activeIds.isEmpty() || targetId !in activeIds) return
        runAsyncAction(context, create = action == ACTION_CREATE_ALIAS)
    }

    private fun runAsyncAction(context: Context, create: Boolean) {
        val pending = goAsync(); val appContext = context.applicationContext; val main = Handler(Looper.getMainLooper())
        widgetScope.launch {
            try {
                val port = AndroidSecureStoreAdapter(SecurePrefsManager(appContext))
                if (create) {
                    val outcome = uniffiRunQuickAliasWorkflow(port, "", "Widget")
                    if (outcome.ok && outcome.aliasName.isNotBlank()) {
                        appContext.getSharedPreferences(WIDGET_PREFS, Context.MODE_PRIVATE).edit().putString(KEY_LAST_ALIAS, outcome.aliasName).apply()
                        main.post { NytheWidgetUpdater.copyAliasWithToast(appContext, outcome.aliasName, outcome.message); NytheWidgetUpdater.updateAll(appContext) }
                    } else main.post { Toast.makeText(appContext, outcome.message, Toast.LENGTH_SHORT).show() }
                } else {
                    val state = uniffiReadQuickWidgetState(port, loadLastAliasHint(appContext))
                    main.post {
                        when {
                            !state.configured -> Toast.makeText(appContext, "Please sign in to Nythe first", Toast.LENGTH_SHORT).show()
                            state.lastAlias.isBlank() -> Toast.makeText(appContext, "Create an alias first", Toast.LENGTH_SHORT).show()
                            else -> NytheWidgetUpdater.copyAliasWithToast(appContext, state.lastAlias)
                        }
                    }
                }
            } catch (e: CancellationException) { throw e }
            catch (_: Throwable) { main.post { Toast.makeText(appContext, "Could not access Nythe storage or connection", Toast.LENGTH_SHORT).show() } }
            finally { pending.finish() }
        }
    }

    companion object {
        private const val ACTION_CREATE_ALIAS = "dev.nythe.app.widget.ACTION_CREATE_ALIAS"
        private const val ACTION_COPY_LAST = "dev.nythe.app.widget.ACTION_COPY_LAST"
        private const val WIDGET_PREFS = "nythe_widget_state"
        private const val KEY_LAST_ALIAS = "last_created_alias"
        private val widgetScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

        fun clearWidgetState(context: Context) {
            context.getSharedPreferences(WIDGET_PREFS, Context.MODE_PRIVATE).edit().clear().apply()
        }

        private fun loadLastAliasHint(context: Context): String =
            context.getSharedPreferences(WIDGET_PREFS, Context.MODE_PRIVATE).getString(KEY_LAST_ALIAS, "").orEmpty()

        fun updateWidgets(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
            val appContext = context.applicationContext
            widgetScope.launch { try { updateWidgetsDurable(appContext, appWidgetManager, appWidgetIds) } catch (e: CancellationException) { throw e } catch (_: Throwable) {} }
        }

        internal suspend fun updateWidgetsDurable(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
            val state = uniffiReadQuickWidgetState(AndroidSecureStoreAdapter(SecurePrefsManager(context)), loadLastAliasHint(context))
            val openPending = NytheWidgetUpdater.openMainPendingIntent(context, 100)
            for (id in appWidgetIds) {
                fun broadcast(code: Int, action: String) = PendingIntent.getBroadcast(
                    context, code,
                    Intent(context, QuickAliasWidgetProvider::class.java).apply {
                        this.action = action
                        component = ComponentName(context, QuickAliasWidgetProvider::class.java)
                        putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, id)
                    },
                    PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
                )
                val createPending = broadcast((id * 4) + 1, ACTION_CREATE_ALIAS)
                val copyPending = broadcast((id * 4) + 2, ACTION_COPY_LAST)
                appWidgetManager.updateAppWidget(id, RemoteViews(context.packageName, R.layout.widget_quick_alias).apply {
                    setTextViewText(R.id.widget_quick_title, state.title)
                    setTextViewText(R.id.widget_quick_subtitle, state.subtitle)
                    setOnClickPendingIntent(R.id.widget_quick_root, openPending)
                    setOnClickPendingIntent(R.id.widget_quick_create_btn, createPending)
                    setOnClickPendingIntent(R.id.widget_quick_copy_btn, copyPending)
                })
            }
        }
    }
}
