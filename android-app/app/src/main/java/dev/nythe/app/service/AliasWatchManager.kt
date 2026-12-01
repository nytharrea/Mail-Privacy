package dev.nythe.app.service

import android.content.Context
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import dev.nythe.app.core.AndroidSecureStoreAdapter
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.uniffiToggleWatchedAlias

/**
 * Coroutine-based API for the encrypted alias watch list.
 * All reads and writes are performed against durable DataStore state.
 */
class AliasWatchManager(context: Context) {
    private val appContext = context.applicationContext

    private suspend fun durablePrefs(): SecurePrefsManager = withContext(Dispatchers.IO) {
        SecurePrefsManager(appContext)
    }

    suspend fun watchedIds(): Set<String> = withContext(Dispatchers.IO) {
        durablePrefs().getWatchedAliasIdsDurable()
    }

    suspend fun isWatched(aliasId: String): Boolean = aliasId in watchedIds()

    suspend fun setWatched(aliasId: String, watched: Boolean): Boolean =
        withContext(Dispatchers.IO) {
            val prefs = durablePrefs()
            val res = uniffiToggleWatchedAlias(AndroidSecureStoreAdapter(prefs), aliasId, watched)
            if (res.updated) {
                AliasWatchWorker.schedule(appContext, res.watchEnabled)
            }
            res.updated
        }

}
