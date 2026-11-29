package dev.nythe.app.security

import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.BackupCodecException
import dev.nythe.app.core.uniffi.BackupPrefValueRecord
import dev.nythe.app.core.uniffi.uniffiBuildSettingsBackupJson
import dev.nythe.app.core.uniffi.uniffiPlanSettingsBackupRestore
import org.json.JSONObject

/** Thin atomic DataStore transaction adapter over Rust `nythe-security::backup_codec`. */
object NytheBackupRepository {
    suspend fun export(prefs: SecurePrefsManager, includeSession: Boolean): JSONObject {
        val stored = prefs.readDurableSnapshot().toString()
        val encoded = try {
            uniffiBuildSettingsBackupJson(stored, includeSession)
        } catch (e: BackupCodecException.InvalidFormat) {
            throw IllegalArgumentException(e.detail, e)
        }
        return JSONObject(encoded)
    }

    suspend fun restore(prefs: SecurePrefsManager, payload: JSONObject, restoreSession: Boolean) {
        val current = prefs.readDurableSnapshot().toString()
        val plan = try {
            uniffiPlanSettingsBackupRestore(payload.toString(), current, restoreSession)
        } catch (e: BackupCodecException.InvalidFormat) {
            throw IllegalArgumentException(e.detail, e)
        }
        val values = linkedMapOf<String, Any?>()
        for (entry in plan.entries) {
            values[entry.key] = when (val v = entry.value) {
                is BackupPrefValueRecord.Text -> v.value
                is BackupPrefValueRecord.Bool -> v.value
                is BackupPrefValueRecord.Int -> v.value
            }
        }
        prefs.writeValuesAndPersist(values)
    }
}
