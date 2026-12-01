package dev.nythe.app.service

import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.appsearch.app.*
import androidx.appsearch.platformstorage.PlatformStorage
import androidx.concurrent.futures.await
import androidx.core.content.pm.ShortcutInfoCompat
import androidx.core.content.pm.ShortcutManagerCompat
import androidx.core.graphics.drawable.IconCompat
import dev.nythe.app.R
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.uniffiMaxAliasSearchShortcuts
import dev.nythe.app.core.uniffi.uniffiProjectAliasSearchIndex
import dev.nythe.app.ui.MainActivity
import dev.nythe.app.ui.model.UiAlias
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Explicitly opted-in, device-local AppSearch and launcher shortcuts projected by Rust. */
object AliasSearchIndex {
    private const val DB = "nythe_aliases"
    private const val NS = "aliases"
    private const val TYPE = "Alias"

    suspend fun replace(context: Context, aliases: List<UiAlias>) = withContext(Dispatchers.IO) {
        if (!SecurePrefsManager(context.applicationContext).readDurableSnapshot().optBoolean("alias_search_enabled", false)) return@withContext
        val max = ShortcutManagerCompat.getMaxShortcutCountPerActivity(context).coerceAtMost(uniffiMaxAliasSearchShortcuts().toInt())
        val projection = uniffiProjectAliasSearchIndex(aliases, max.toUInt())

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            runCatching {
                val session = PlatformStorage.createSearchSessionAsync(PlatformStorage.SearchContext.Builder(context, DB).build()).await()
                try {
                    val schema = AppSearchSchema.Builder(TYPE).addProperty(
                        AppSearchSchema.StringPropertyConfig.Builder("email")
                            .setCardinality(AppSearchSchema.PropertyConfig.CARDINALITY_OPTIONAL)
                            .setTokenizerType(AppSearchSchema.StringPropertyConfig.TOKENIZER_TYPE_PLAIN)
                            .setIndexingType(AppSearchSchema.StringPropertyConfig.INDEXING_TYPE_PREFIXES)
                            .build()
                    ).build()
                    session.setSchemaAsync(SetSchemaRequest.Builder().addSchemas(schema).setSchemaTypeDisplayedBySystem(TYPE, true).setForceOverride(true).build()).await()
                    session.removeAsync("", SearchSpec.Builder().addFilterNamespaces(NS).build()).await()
                    for (batch in projection.documents.chunked(100)) {
                        val req = PutDocumentsRequest.Builder()
                        batch.forEach { d -> req.addGenericDocuments(GenericDocument.Builder<GenericDocument.Builder<*>>(NS, d.id, TYPE).setPropertyString("email", d.email).build()) }
                        session.putAsync(req.build()).await()
                    }
                } finally { session.close() }
            }
        }
        runCatching {
            val shortcuts = projection.shortcuts.map { spec ->
                val intent = Intent(context, MainActivity::class.java).apply {
                    action = Intent.ACTION_VIEW
                    putExtra(AliasWatchWorker.EXTRA_WATCHED_ALIAS_ID, spec.aliasId)
                    flags = Intent.FLAG_ACTIVITY_CLEAR_TOP or Intent.FLAG_ACTIVITY_NEW_TASK
                }
                ShortcutInfoCompat.Builder(context, spec.shortcutId)
                    .setShortLabel(spec.shortLabel).setLongLabel(spec.longLabel)
                    .setIcon(IconCompat.createWithResource(context, R.mipmap.ic_launcher))
                    .setIntent(intent).build()
            }
            ShortcutManagerCompat.setDynamicShortcuts(context, shortcuts)
        }
    }

    suspend fun clear(context: Context) = withContext(Dispatchers.IO) {
        runCatching { ShortcutManagerCompat.removeAllDynamicShortcuts(context) }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            runCatching {
                val session = PlatformStorage.createSearchSessionAsync(PlatformStorage.SearchContext.Builder(context, DB).build()).await()
                try { session.removeAsync("", SearchSpec.Builder().addFilterNamespaces(NS).build()).await() } finally { session.close() }
            }
        }
    }
}
