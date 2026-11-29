package dev.nythe.app.ui.intent

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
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
import dev.nythe.app.core.AndroidSecureStoreAdapter
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.ReverseAliasBootstrapRecord
import dev.nythe.app.core.uniffi.uniffiExtractReverseSendTargetEmail
import dev.nythe.app.core.uniffi.uniffiReadReverseAliasBootstrap
import dev.nythe.app.ui.sheets.ReverseAliasComposerContent
import dev.nythe.app.ui.theme.NytheAccentPalette
import dev.nythe.app.ui.theme.NytheTheme
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class ReverseAliasSendActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val initialTarget = uniffiExtractReverseSendTargetEmail(
            intent?.action.orEmpty(),
            intent?.data?.schemeSpecificPart.orEmpty(),
            intent?.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString().orEmpty()
        )
        setContent {
            var boot by remember {
                mutableStateOf(ReverseAliasBootstrapRecord(-1, false, false, "monochrome", "mailx.net", "example.alias@example.net", emptyList()))
            }
            LaunchedEffect(Unit) {
                boot = try {
                    withContext(Dispatchers.IO) { uniffiReadReverseAliasBootstrap(AndroidSecureStoreAdapter(SecurePrefsManager(applicationContext))) }
                } catch (e: CancellationException) { throw e } catch (_: Throwable) { boot }
            }
            val isDark = when (boot.darkModeMode) { 1 -> true; 0 -> false; else -> isSystemInDarkTheme() }
            NytheTheme(isDark, boot.dynamicColorEnabled, boot.amoledDarkEnabled, NytheAccentPalette.fromKey(boot.accentPaletteKey)) {
                Box(Modifier.fillMaxSize().padding(16.dp), contentAlignment = Alignment.Center) {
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
                }
            }
        }
    }

    private fun copyToClip(generated: String) {
        (getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager).setPrimaryClip(ClipData.newPlainText("Nythe Reverse Alias", generated))
        Toast.makeText(this, "Reverse-alias copied: $generated", Toast.LENGTH_SHORT).show()
    }
}
