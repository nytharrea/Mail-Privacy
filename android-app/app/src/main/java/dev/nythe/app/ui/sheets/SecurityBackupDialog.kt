package dev.nythe.app.ui.sheets

import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.Alignment
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.unit.sp
import dev.nythe.app.core.uniffi.uniffiBackupPolicy
import dev.nythe.app.core.uniffi.uniffiCanSubmitBackupPassword
import dev.nythe.app.core.uniffi.uniffiEvaluatePasswordLength
import dev.nythe.app.ui.components.NytheInputField
import dev.nythe.app.ui.components.NytheModernDialog
import dev.nythe.app.ui.components.NytheSegmentedControl
import dev.nythe.app.ui.theme.NytheIcons
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.security.EncryptedBackupCodec
import dev.nythe.app.security.NytheBackupRepository
import dev.nythe.app.ui.MainActivity

/** SAF-based encrypted backup/restore; does not ask for broad storage permission. */
@Composable
fun SecurityBackupDialog(onDismiss: () -> Unit, onRestored: () -> Unit = {}) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    val policy = remember { uniffiBackupPolicy() }
    var password by remember { mutableStateOf("") }
    var includeSession by remember { mutableStateOf(false) }
    var restoreSession by remember { mutableStateOf(false) }
    var busy by remember { mutableStateOf(false) }
    var message by remember { mutableStateOf("") }
    var confirmRestore by remember { mutableStateOf(false) }
    var pendingRestoreUri by remember { mutableStateOf<Uri?>(null) }

    fun runBackup(uri: Uri, restore: Boolean) {
        if (busy) return
        val secret = password.toCharArray()
        password = ""
        busy = true
        scope.launch {
            try {
                withContext(Dispatchers.IO) {
                    val prefs = SecurePrefsManager(context.applicationContext)
                    if (restore) {
                        val bytes = context.contentResolver.openInputStream(uri)?.use {
                            // Reject excessive input before decoding, even from untrusted providers.
                            val out = java.io.ByteArrayOutputStream()
                            val buf = ByteArray(8192)
                            while (true) {
                                val count = it.read(buf)
                                if (count < 0) break
                                require((out.size() + count).toULong() <= policy.maxBackupBytes) { policy.maxBytesError }
                                out.write(buf, 0, count)
                            }
                            out.toByteArray()
                        } ?: error("Cannot read selected file")
                        try {
                            val payload = EncryptedBackupCodec.decrypt(bytes, secret)
                            NytheBackupRepository.restore(prefs, payload, restoreSession)
                        } finally {
                            bytes.fill(0)
                        }
                    } else {
                        val payload = NytheBackupRepository.export(prefs, includeSession)
                        val bytes = EncryptedBackupCodec.encrypt(payload, secret)
                        try {
                            context.contentResolver.openOutputStream(uri, "wt")?.use { it.write(bytes) }
                                ?: error("Cannot write selected file")
                        } finally {
                            bytes.fill(0)
                        }
                    }
                }
                message = if (restore) "Backup restored. Reloading Nythe…" else "Encrypted backup saved"
                if (restore) {
                    onRestored()
                    onDismiss()
                }
            } catch (e: CancellationException) {
                throw e
            } catch (e: Exception) {
                message = "Backup operation failed: ${e.message ?: e.javaClass.simpleName}"
            } finally {
                secret.fill('\u0000')
                busy = false
            }
        }
    }

    val create = rememberLauncherForActivityResult(ActivityResultContracts.CreateDocument("application/octet-stream")) { uri ->
        (context as? MainActivity)?.setExternalDocumentFlow(false)
        if (uri != null) runBackup(uri, restore = false)
    }
    val open = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        (context as? MainActivity)?.setExternalDocumentFlow(false)
        if (uri != null) {
            pendingRestoreUri = uri
            confirmRestore = true
        }
    }

    var modeIdx by remember { mutableIntStateOf(0) }
    val isRestoreMode = modeIdx == 1
    val scheme = MaterialTheme.colorScheme
    val pwProgress = remember(password, policy.minPasswordChars) { uniffiEvaluatePasswordLength(password, policy.minPasswordChars) }
    val canSubmit = !busy && uniffiCanSubmitBackupPassword(password, isRestoreMode)

    NytheModernDialog(
        title = "Encrypted Backup",
        subtitle = "Settings and watched aliases are backed up locally.",
        icon = NytheIcons.ShieldCheck,
        confirmText = if (isRestoreMode) "Select File" else "Export File",
        confirmEnabled = canSubmit,
        dismissText = "Close",
        onConfirm = {
            (context as? MainActivity)?.setExternalDocumentFlow(true)
            if (isRestoreMode) {
                runCatching { open.launch(arrayOf("application/octet-stream", "*/*")) }.onFailure {
                    (context as? MainActivity)?.setExternalDocumentFlow(false)
                    message = "Could not open file picker"
                }
            } else {
                runCatching { create.launch("nythe-backup.nythebkp") }.onFailure {
                    (context as? MainActivity)?.setExternalDocumentFlow(false)
                    message = "Could not open file picker"
                }
            }
        },
        onDismiss = { if (!busy) onDismiss() }
    ) {
        NytheSegmentedControl(listOf("Export", "Restore"), modeIdx, { modeIdx = it }, compact = true)
        NytheInputField(
            value = password,
            onValueChange = { password = it },
            label = "Backup password (${policy.minPasswordChars}+ chars)",
            isPassword = true
        )
        Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            LinearProgressIndicator(
                progress = { pwProgress.progress },
                color = if (pwProgress.meetsMinimum) scheme.primary else scheme.secondary,
                trackColor = scheme.surfaceContainerHigh,
                modifier = Modifier.weight(1f).height(4.dp)
            )
            Text(
                if (pwProgress.meetsMinimum) "${pwProgress.length}/${pwProgress.minLen} ✓" else "${pwProgress.length}/${pwProgress.minLen}",
                fontSize = 11.sp,
                fontFamily = FontFamily.Monospace,
                color = if (pwProgress.meetsMinimum) scheme.primary else scheme.onSurfaceVariant
            )
        }
        Row(verticalAlignment = Alignment.CenterVertically) {
            if (isRestoreMode) {
                Checkbox(checked = restoreSession, onCheckedChange = { restoreSession = it })
                Text("Restore sign-in credentials if present", style = MaterialTheme.typography.bodySmall, color = scheme.onSurface)
            } else {
                Checkbox(checked = includeSession, onCheckedChange = { includeSession = it })
                Text("Include sign-in credentials in backup", style = MaterialTheme.typography.bodySmall, color = scheme.onSurface)
            }
        }
        if (message.isNotBlank()) Text(message, style = MaterialTheme.typography.bodySmall, color = scheme.primary)
        if (busy) LinearProgressIndicator(modifier = Modifier.fillMaxWidth())
    }
    if (confirmRestore) {
        AlertDialog(
            onDismissRequest = { confirmRestore = false },
            title = { Text("Restore settings?") },
            text = { Text("This will overwrite local settings and watched aliases. Credentials will only be replaced if selected. App lock and search indexing stay off until re-enabled.") },
            confirmButton = {
                TextButton(onClick = {
                    confirmRestore = false
                    pendingRestoreUri?.let { runBackup(it, restore = true) }
                    pendingRestoreUri = null
                }) { Text("Restore") }
            },
            dismissButton = { TextButton(onClick = { confirmRestore = false }) { Text("Cancel") } }
        )
    }
}
