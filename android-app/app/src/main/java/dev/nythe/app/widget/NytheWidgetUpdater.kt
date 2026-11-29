package dev.nythe.app.widget

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.content.ClipData
import android.content.ClipboardManager
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.widget.Toast
import dev.nythe.app.R
import dev.nythe.app.ui.MainActivity

object NytheWidgetUpdater {
    fun updateAll(context: Context) {
        val manager = AppWidgetManager.getInstance(context)
        manager.getAppWidgetIds(ComponentName(context, QuickAliasWidgetProvider::class.java)).takeIf { it.isNotEmpty() }?.let {
            QuickAliasWidgetProvider.updateWidgets(context, manager, it)
        }
        manager.getAppWidgetIds(ComponentName(context, PrivacyStatsWidgetProvider::class.java)).takeIf { it.isNotEmpty() }?.let {
            PrivacyStatsWidgetProvider.updateWidgets(context, manager, it)
        }
        manager.getAppWidgetIds(ComponentName(context, PinnedAliasesWidgetProvider::class.java)).takeIf { it.isNotEmpty() }?.let {
            manager.notifyAppWidgetViewDataChanged(it, R.id.widget_pinned_list)
            PinnedAliasesWidgetProvider.updateWidgets(context, manager, it)
        }
    }

    internal fun openMainPendingIntent(context: Context, requestCode: Int): PendingIntent =
        PendingIntent.getActivity(
            context, requestCode,
            Intent(context, MainActivity::class.java).apply { flags = Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP },
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE
        )

    internal fun copyAliasWithToast(context: Context, alias: String, toast: String = "Copied: $alias") {
        (context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(ClipData.newPlainText("Nythe Alias", alias))
        Toast.makeText(context, toast, Toast.LENGTH_SHORT).show()
    }
}
