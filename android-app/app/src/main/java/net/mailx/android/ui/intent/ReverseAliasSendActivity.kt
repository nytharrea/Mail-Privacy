package net.mailx.android.ui.intent

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.selection.SelectionContainer
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import net.mailx.android.core.AndroidSecureStoreAdapter
import net.mailx.android.core.SecurePrefsManager
import net.mailx.android.core.uniffi.ReverseAliasBootstrapRecord
import net.mailx.android.core.uniffi.uniffiReadReverseAliasBootstrap
import net.mailx.android.core.uniffi.uniffiReverseAlias
import net.mailx.android.ui.theme.MailxAccentPalette
import net.mailx.android.ui.theme.MailxIcons
import net.mailx.android.ui.theme.MailxTheme

class ReverseAliasSendActivity : ComponentActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val initialTarget = extractTargetEmail(intent)

        setContent {
            var boot by remember {
                mutableStateOf(
                    ReverseAliasBootstrapRecord(
                        darkModeMode = -1,
                        dynamicColorEnabled = false,
                        amoledDarkEnabled = false,
                        accentPaletteKey = "monochrome",
                        defaultDomain = "mailx.net",
                        defaultAlias = "example.alias@mailx.net",
                        availableAliases = emptyList()
                    )
                )
            }
            LaunchedEffect(Unit) {
                boot = try {
                    withContext(Dispatchers.IO) {
                        uniffiReadReverseAliasBootstrap(
                            AndroidSecureStoreAdapter(SecurePrefsManager(applicationContext))
                        )
                    }
                } catch (e: CancellationException) {
                    throw e
                } catch (_: Throwable) {
                    boot
                }
            }

            val isDark = when (boot.darkModeMode) {
                1 -> true
                0 -> false
                else -> isSystemInDarkTheme()
            }
            MailxTheme(
                darkTheme = isDark,
                dynamicColor = boot.dynamicColorEnabled,
                amoledDark = boot.amoledDarkEnabled,
                accentPalette = MailxAccentPalette.fromKey(boot.accentPaletteKey)
            ) {
                ReverseAliasDialogCard(
                    initialAlias = boot.defaultAlias,
                    availableAliases = boot.availableAliases,
                    initialTargetEmail = initialTarget,
                    onCopyAndClose = { generated ->
                        copyToClip(generated)
                        finish()
                    },
                    onOpenMailClient = { generated ->
                        copyToClip(generated)
                        runCatching {
                            startActivity(Intent.createChooser(Intent(Intent.ACTION_SENDTO, Uri.parse("mailto:$generated")), "Send Email"))
                        }
                        finish()
                    },
                    onDismiss = { finish() }
                )
            }
        }
    }

    private fun copyToClip(generated: String) {
        val cb = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
        cb.setPrimaryClip(ClipData.newPlainText("Mailx Reverse Alias", generated))
        Toast.makeText(this, "Reverse-alias copied: $generated", Toast.LENGTH_SHORT).show()
    }

    private fun extractTargetEmail(intent: Intent?): String = when (intent?.action) {
        Intent.ACTION_SENDTO -> intent.data?.schemeSpecificPart.orEmpty().substringBefore("?").trim()
        Intent.ACTION_PROCESS_TEXT -> intent.getCharSequenceExtra(Intent.EXTRA_PROCESS_TEXT)?.toString().orEmpty().trim().takeIf { "@" in it }.orEmpty()
        else -> ""
    }
}

@Composable
private fun ReverseAliasDialogCard(
    initialAlias: String,
    availableAliases: List<String>,
    initialTargetEmail: String,
    onCopyAndClose: (String) -> Unit,
    onOpenMailClient: (String) -> Unit,
    onDismiss: () -> Unit
) {
    var senderAlias by remember { mutableStateOf(initialAlias) }
    var aliasEdited by remember { mutableStateOf(false) }
    var targetEmail by remember { mutableStateOf(initialTargetEmail) }
    var generated by remember { mutableStateOf("") }
    var errorMessage by remember { mutableStateOf<String?>(null) }

    fun recompute(aliasStr: String, targetStr: String) {
        if (targetStr.isBlank()) {
            generated = ""; errorMessage = null; return
        }
        val res = uniffiReverseAlias(aliasStr, targetStr)
        generated = if (res.ok) res.address else ""
        errorMessage = res.error
    }

    LaunchedEffect(initialAlias) {
        if (!aliasEdited && initialAlias != senderAlias) senderAlias = initialAlias
        if (targetEmail.isNotBlank()) recompute(senderAlias, targetEmail)
    }

    Box(Modifier.fillMaxSize().padding(16.dp), contentAlignment = Alignment.Center) {
        Surface(shape = RoundedCornerShape(22.dp), color = MaterialTheme.colorScheme.surface, tonalElevation = 6.dp, modifier = Modifier.fillMaxWidth()) {
            Column(Modifier.fillMaxWidth().padding(18.dp), verticalArrangement = Arrangement.spacedBy(10.dp)) {
                Text("Send via Mailx Alias", style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
                Text("Generate a relay address so your recipient only sees your alias.", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())

                if (availableAliases.size > 1) {
                    Row(Modifier.fillMaxWidth().horizontalScroll(rememberScrollState()), horizontalArrangement = Arrangement.spacedBy(6.dp)) {
                        availableAliases.take(10).forEach { candidate ->
                            FilterChip(
                                selected = senderAlias == candidate,
                                onClick = { aliasEdited = true; senderAlias = candidate; recompute(candidate, targetEmail) },
                                label = { Text(candidate, maxLines = 1, fontSize = 12.sp) }
                            )
                        }
                    }
                }

                OutlinedTextField(
                    value = senderAlias,
                    onValueChange = { aliasEdited = true; senderAlias = it; recompute(it, targetEmail) },
                    label = { Text("Sender Alias") },
                    leadingIcon = { Icon(MailxIcons.AtSign, null) },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.fillMaxWidth()
                )
                OutlinedTextField(
                    value = targetEmail,
                    onValueChange = { targetEmail = it; recompute(senderAlias, it) },
                    label = { Text("Recipient Email") },
                    leadingIcon = { Icon(MailxIcons.User, null) },
                    singleLine = true,
                    shape = RoundedCornerShape(12.dp),
                    modifier = Modifier.fillMaxWidth()
                )
                errorMessage?.let { Text(it, style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.error) }
                if (generated.isNotEmpty()) {
                    Surface(shape = RoundedCornerShape(12.dp), color = MaterialTheme.colorScheme.surfaceContainerHigh, modifier = Modifier.fillMaxWidth()) {
                        SelectionContainer {
                            Text(generated, fontFamily = FontFamily.Monospace, fontWeight = FontWeight.Bold, fontSize = 12.sp, color = MaterialTheme.colorScheme.primary, modifier = Modifier.padding(12.dp))
                        }
                    }
                }
                Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                    FilledTonalButton(enabled = generated.isNotEmpty(), onClick = { onCopyAndClose(generated) }, modifier = Modifier.weight(1f), shape = CircleShape) {
                        Icon(MailxIcons.Copy, null, Modifier.size(16.dp)); Spacer(Modifier.width(6.dp)); Text("Copy")
                    }
                    Button(enabled = generated.isNotEmpty(), onClick = { onOpenMailClient(generated) }, modifier = Modifier.weight(1f), shape = CircleShape) {
                        Icon(MailxIcons.External, null, Modifier.size(16.dp)); Spacer(Modifier.width(6.dp)); Text("Compose")
                    }
                }
                TextButton(onClick = onDismiss, modifier = Modifier.align(Alignment.CenterHorizontally)) { Text("Close") }
            }
        }
    }
}
