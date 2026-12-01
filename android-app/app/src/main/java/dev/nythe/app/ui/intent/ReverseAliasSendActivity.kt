package dev.nythe.app.ui.intent

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.view.WindowManager
import android.widget.Toast
import androidx.activity.compose.setContent
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricPrompt
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import dev.nythe.app.core.AndroidSecureStoreAdapter
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.uniffiDefaultReverseAliasBootstrap
import dev.nythe.app.core.uniffi.uniffiExtractReverseSendTargetEmail
import dev.nythe.app.core.uniffi.uniffiFailClosedVaultLockState
import dev.nythe.app.core.uniffi.uniffiReadReverseAliasBootstrap
import dev.nythe.app.core.uniffi.uniffiReadVaultLockState
import dev.nythe.app.core.uniffi.uniffiResolveDarkMode
import dev.nythe.app.ui.model.copyToClipboard
import dev.nythe.app.ui.sheets.ReverseAliasComposerContent
import dev.nythe.app.ui.theme.NytheAccentPalette
import dev.nythe.app.ui.theme.NytheTheme
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class ReverseAliasSendActivity : FragmentActivity() {
    private var unlocked by mutableStateOf(false)
    private var requiresLock by mutableStateOf(true)
    private var lockChecked by mutableStateOf(false)
    private var promptShowing = false

    private fun promptUnlock() {
        if (promptShowing) return
        val auth = if (Build.VERSION.SDK_INT >= 30) {
            BiometricManager.Authenticators.BIOMETRIC_STRONG or BiometricManager.Authenticators.DEVICE_CREDENTIAL
        } else {
            BiometricManager.Authenticators.BIOMETRIC_WEAK
        }
        if (BiometricManager.from(this).canAuthenticate(auth) != BiometricManager.BIOMETRIC_SUCCESS) {
            Toast.makeText(this, "Unlock Nythe biometrics or device screen lock first", Toast.LENGTH_LONG).show()
            finish()
            return
        }
        promptShowing = true
        val prompt = BiometricPrompt(this, ContextCompat.getMainExecutor(this), object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                promptShowing = false
                unlocked = true
            }
            override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
                promptShowing = false
                finish()
            }
        })
        val info = BiometricPrompt.PromptInfo.Builder()
            .setTitle("Unlock Nythe")
            .setSubtitle("Confirm your identity to access private aliases")
            .setAllowedAuthenticators(auth)
        if (Build.VERSION.SDK_INT < 30) info.setNegativeButtonText("Cancel")
        prompt.authenticate(info.build())
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.setFlags(
            WindowManager.LayoutParams.FLAG_SECURE,
            WindowManager.LayoutParams.FLAG_SECURE
        )
        if (Build.VERSION.SDK_INT >= 33) setRecentsScreenshotEnabled(false)

        val initialTarget = uniffiExtractReverseSendTargetEmail(
            intent?.action.orEmpty(),
            intent?.data?.schemeSpecificPart.orEmpty(),
            intent?.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString().orEmpty()
        )
        setContent {
            var boot by remember {
                mutableStateOf(uniffiDefaultReverseAliasBootstrap())
            }
            LaunchedEffect(Unit) {
                val lockState = try {
                    withContext(Dispatchers.IO) {
                        uniffiReadVaultLockState(AndroidSecureStoreAdapter(SecurePrefsManager(applicationContext)))
                    }
                } catch (e: CancellationException) { throw e } catch (_: Throwable) {
                    uniffiFailClosedVaultLockState()
                }
                requiresLock = lockState.requiresLock
                val blockShots = lockState.blockScreenshotsEnabled
                if (blockShots) {
                    window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
                } else {
                    window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
                }
                if (Build.VERSION.SDK_INT >= 33) {
                    setRecentsScreenshotEnabled(!blockShots)
                }
                unlocked = !requiresLock
                lockChecked = true
                if (requiresLock) promptUnlock()
            }
            LaunchedEffect(unlocked, lockChecked) {
                if (!lockChecked || !unlocked) return@LaunchedEffect
                boot = try {
                    withContext(Dispatchers.IO) { uniffiReadReverseAliasBootstrap(AndroidSecureStoreAdapter(SecurePrefsManager(applicationContext))) }
                } catch (e: CancellationException) { throw e } catch (_: Throwable) { boot }
            }
            val isDark = uniffiResolveDarkMode(boot.darkModeMode, isSystemInDarkTheme())
            NytheTheme(isDark, boot.dynamicColorEnabled, boot.amoledDarkEnabled, NytheAccentPalette.fromKey(boot.accentPaletteKey)) {
                Box(Modifier.fillMaxSize().padding(16.dp), contentAlignment = Alignment.Center) {
                    if (lockChecked && unlocked) {
                        Surface(shape = RoundedCornerShape(22.dp), color = MaterialTheme.colorScheme.surface, tonalElevation = 6.dp, modifier = Modifier.fillMaxWidth()) {
                            Column(Modifier.fillMaxWidth().padding(18.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                                Text("Send via Nythe Alias", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
                                Text("Generate a relay address so your recipient only sees your alias.", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
                                ReverseAliasComposerContent(
                                    initialAlias = boot.defaultAlias,
                                    availableAliases = boot.availableAliases,
                                    initialTargetEmail = initialTarget,
                                    sendButtonLabel = "Compose",
                                    onCopy = { copyToClip(it); finish() },
                                    onSend = { generated ->
                                        copyToClip(generated)
                                        runCatching { startActivity(Intent.createChooser(Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:$generated")), "Send Email")) }
                                        finish()
                                    }
                                )
                                TextButton(onClick = { finish() }, modifier = Modifier.align(Alignment.CenterHorizontally)) { Text("Close") }
                            }
                        }
                    } else if (lockChecked) {
                        Surface(shape = RoundedCornerShape(22.dp), color = MaterialTheme.colorScheme.surface, tonalElevation = 6.dp, modifier = Modifier.fillMaxWidth()) {
                            Column(Modifier.fillMaxWidth().padding(22.dp), horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(12.dp)) {
                                Text("Nythe Vault Locked", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.Bold)
                                Button(onClick = { promptUnlock() }) { Text("Unlock") }
                                TextButton(onClick = { finish() }) { Text("Cancel") }
                            }
                        }
                    }
                }
            }
        }
    }

    private fun copyToClip(generated: String) {
        copyToClipboard(this, "Nythe Reverse Alias", generated, toastMessage = "Reverse-alias copied: $generated", showToast = true, isSensitive = true)
    }
}
