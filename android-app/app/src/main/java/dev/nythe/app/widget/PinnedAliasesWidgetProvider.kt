package dev.nythe.app.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.widget.RemoteViews
import dev.nythe.app.R

class PinnedAliasesWidgetProvider : AppWidgetProvider() {
    override fun onUpdate(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) =
        updateWidgets(context, appWidgetManager, appWidgetIds)

    override fun onReceive(context: Context, intent: Intent) {
        super.onReceive(context, intent)
        when (intent.action) {
            ACTION_COPY_ITEM -> intent.getStringExtra(EXTRA_ALIAS_EMAIL).orEmpty().takeIf { it.isNotBlank() }?.let {
                NytheWidgetUpdater.copyAliasWithToast(context, it)
            }
            ACTION_REFRESH_LIST -> {
                val manager = AppWidgetManager.getInstance(context)
                val ids = manager.getAppWidgetIds(ComponentName(context, PinnedAliasesWidgetProvider::class.java))
                manager.notifyAppWidgetViewDataChanged(ids, R.id.widget_pinned_list)
                updateWidgets(context, manager, ids)
            }
        }
    }

    companion object {
        const val ACTION_COPY_ITEM = "dev.nythe.app.widget.ACTION_COPY_PINNED_ITEM"
        const val EXTRA_ALIAS_EMAIL = "extra_alias_email"
        private const val ACTION_REFRESH_LIST = "dev.nythe.app.widget.ACTION_REFRESH_PINNED"

        fun updateWidgets(context: Context, appWidgetManager: AppWidgetManager, appWidgetIds: IntArray) {
            val openPending = NytheWidgetUpdater.openMainPendingIntent(context, 300)
            val refreshPending = PendingIntent.getBroadcast(
                context, 301,
                Intent(context, PinnedAliasesWidgetProvider::class.java).apply { action = ACTION_REFRESH_LIST; component = ComponentName(context, PinnedAliasesWidgetProvider::class.java) },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
            )
            val itemPending = PendingIntent.getBroadcast(
                context, 302,
                Intent(context, PinnedAliasesWidgetProvider::class.java).apply { action = ACTION_COPY_ITEM; component = ComponentName(context, PinnedAliasesWidgetProvider::class.java) },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_MUTABLE
            )
            for (appWidgetId in appWidgetIds) {
                val views = RemoteViews(context.packageName, R.layout.widget_pinned_aliases)
                val svcIntent = Intent(context, PinnedAliasesWidgetService::class.java).apply {
                    putExtra(AppWidgetManager.EXTRA_APPWIDGET_ID, appWidgetId)
                    data = Uri.parse(toUri(Intent.URI_INTENT_SCHEME))
                }
                @Suppress("DEPRECATION")
                views.setRemoteAdapter(R.id.widget_pinned_list, svcIntent)
                views.setEmptyView(R.id.widget_pinned_list, R.id.widget_pinned_empty)
                views.setPendingIntentTemplate(R.id.widget_pinned_list, itemPending)
                views.setOnClickPendingIntent(R.id.widget_pinned_header, openPending)
                views.setOnClickPendingIntent(R.id.widget_pinned_refresh_btn, refreshPending)
                appWidgetManager.updateAppWidget(appWidgetId, views)
            }
        }
    }
}
