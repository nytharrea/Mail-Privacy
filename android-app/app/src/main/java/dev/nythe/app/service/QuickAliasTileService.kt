package dev.nythe.app.service

import android.content.Context
import android.os.Build
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService
import android.widget.Toast
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import dev.nythe.app.core.AndroidSecureStoreAdapter
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.QuickTileStateRecord
import dev.nythe.app.core.uniffi.uniffiReadQuickTileState
import dev.nythe.app.core.uniffi.uniffiRunQuickAliasWorkflow
import java.util.concurrent.atomic.AtomicBoolean

class QuickAliasTileService : TileService() {

    private val serviceScope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private val isCreating = AtomicBoolean(false)

    override fun onStartListening() {
        super.onStartListening()
        serviceScope.launch {
            val state = runCatching {
                withContext(Dispatchers.IO) {
                    uniffiReadQuickTileState(AndroidSecureStoreAdapter(SecurePrefsManager(applicationContext)))
                }
            }.getOrNull()
            if (!isCreating.get()) applyIdleTileState(state)
        }
    }

    override fun onClick() {
        super.onClick()
        if (isLocked) {
            unlockAndRun { handleTileClick() }
        } else {
            handleTileClick()
        }
    }

    private fun handleTileClick() {
        if (!isCreating.compareAndSet(false, true)) return
        serviceScope.launch {
            var latestState: QuickTileStateRecord? = null
            try {
                updateTileState(Tile.STATE_ACTIVE, "Creating...")
                val (state, outcome) = withContext(Dispatchers.IO) {
                    val port = AndroidSecureStoreAdapter(SecurePrefsManager(applicationContext))
                    uniffiReadQuickTileState(port) to uniffiRunQuickAliasWorkflow(port, "", "Quick Tile")
                }
                latestState = state
                if (outcome.ok && outcome.aliasName.isNotBlank()) {
                    dev.nythe.app.ui.model.copyToClipboard(applicationContext, "Nythe Alias", outcome.aliasName, toastMessage = "Copied: ${outcome.aliasName}", showToast = true, isSensitive = true)
                    dev.nythe.app.widget.NytheWidgetUpdater.updateAll(applicationContext)
                } else {
                    Toast.makeText(applicationContext, outcome.message, Toast.LENGTH_LONG).show()
                }
            } catch (e: CancellationException) {
                throw e
            } catch (_: Throwable) {
                Toast.makeText(applicationContext, "Could not create alias", Toast.LENGTH_LONG).show()
            } finally {
                isCreating.set(false)
                applyIdleTileState(latestState)
            }
        }
    }

    override fun onDestroy() {
        serviceScope.cancel()
        super.onDestroy()
    }

    private fun applyIdleTileState(state: QuickTileStateRecord?) {
        if (state != null && state.configured) {
            updateTileState(Tile.STATE_INACTIVE, state.defaultDomain)
        } else {
            updateTileState(Tile.STATE_UNAVAILABLE, "Not signed in")
        }
    }

    private fun updateTileState(tileState: Int, tileSubtitle: String) {
        qsTile?.apply {
            state = tileState
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) subtitle = tileSubtitle
            updateTile()
        }
    }
}
