package dev.nythe.app.widget

import android.content.Context
import android.content.Intent
import android.os.Binder
import android.widget.RemoteViews
import android.widget.RemoteViewsService
import dev.nythe.app.R
import dev.nythe.app.core.AndroidSecureStoreAdapter
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.PinnedWidgetRowRecord
import dev.nythe.app.core.uniffi.uniffiReadPinnedAliasesWidget

class PinnedAliasesWidgetService : RemoteViewsService() {
    override fun onGetViewFactory(intent: Intent): RemoteViewsFactory =
        PinnedAliasesRemoteFactory(applicationContext)
}

private class PinnedAliasesRemoteFactory(
    private val context: Context
) : RemoteViewsService.RemoteViewsFactory {

    @Volatile
    private var rows: List<PinnedWidgetRowRecord> = emptyList()

    override fun onCreate() {}

    override fun onDataSetChanged() {
        val token = Binder.clearCallingIdentity()
        try {
            rows = runCatching {
                val port = AndroidSecureStoreAdapter(SecurePrefsManager(context))
                uniffiReadPinnedAliasesWidget(port, 12u)
            }.getOrDefault(emptyList())
        } finally {
            Binder.restoreCallingIdentity(token)
        }
    }

    override fun onDestroy() {
        rows = emptyList()
    }

    override fun getCount(): Int = rows.size

    override fun getViewAt(position: Int): RemoteViews {
        val row = rows.getOrNull(position)
            ?: return RemoteViews(context.packageName, R.layout.widget_pinned_alias_item)
        return RemoteViews(context.packageName, R.layout.widget_pinned_alias_item).apply {
            setTextViewText(R.id.widget_item_email, row.name)
            setTextViewText(R.id.widget_item_meta, row.meta)
            setOnClickFillInIntent(
                R.id.widget_pinned_item_root,
                Intent().putExtra(PinnedAliasesWidgetProvider.EXTRA_ALIAS_EMAIL, row.name)
            )
        }
    }

    override fun getLoadingView(): RemoteViews? = null
    override fun getViewTypeCount(): Int = 1
    override fun getItemId(position: Int): Long = position.toLong()
    override fun hasStableIds(): Boolean = true
}
