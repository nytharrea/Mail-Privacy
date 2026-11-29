package net.mailx.android.ui.screens

import android.content.ClipboardManager
import android.content.Context
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.text.LocalAutofillHighlightColor
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import net.mailx.android.ui.components.*
import net.mailx.android.ui.model.AuthUiState
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.MailxIcons

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SetupScreen(
    authState: AuthUiState,
    onBaseUrlChange: (String) -> Unit,
    onLoginModeChange: (String) -> Unit,
    onEmailChange: (String) -> Unit,
    onPasswordChange: (String) -> Unit,
    onOtpChange: (String) -> Unit,
    onDismissTotp: () -> Unit = {},
    onAccessKeyChange: (String) -> Unit,
    onConnectWithCredentials: () -> Unit,
    onConnectWithPasskey: (Context) -> Unit = {},
    onConnectWithAccessKey: () -> Unit,
    onInitiatePasswordReset: (email: String) -> Unit = {},
    onConfirmPasswordReset: (otpToken: String, newPassword: String) -> Unit = { _, _ -> }
) {
    val context = LocalContext.current
    val scheme = MaterialTheme.colorScheme
    val semantics = LocalMailxSemanticColors.current
    var showSecret by remember { mutableStateOf(false) }
    var showResetPasswordDialog by remember { mutableStateOf(false) }
    val isOfficial = authState.baseUrl.contains("api.mailx.net") || authState.baseUrl.isBlank()
    val isCredentialsMode = authState.loginMode == "credentials"
    val cleanFieldColors = mailxTextFieldColors()

    CompositionLocalProvider(LocalAutofillHighlightColor provides Color.Transparent) {
        Box(Modifier.fillMaxSize().background(scheme.background).windowInsetsPadding(WindowInsets.safeDrawing)) {
            Column(
                modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(20.dp),
                verticalArrangement = Arrangement.spacedBy(16.dp),
                horizontalAlignment = Alignment.CenterHorizontally
            ) {
                Surface(shape = RoundedCornerShape(20.dp), color = scheme.surfaceContainerLow, border = BorderStroke(0.75.dp, scheme.outlineVariant), modifier = Modifier.fillMaxWidth()) {
                    Row(
                        modifier = Modifier.fillMaxWidth().background(Brush.horizontalGradient(listOf(scheme.primary.copy(alpha = 0.08f), Color.Transparent))).padding(18.dp),
                        verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp)
                    ) {
                        Surface(shape = RoundedCornerShape(14.dp), color = scheme.surfaceContainer, border = BorderStroke(0.75.dp, scheme.outlineVariant), modifier = Modifier.size(54.dp)) {
                            Box(contentAlignment = Alignment.Center) { MailxBrandEmblem(size = 52.dp) }
                        }
                        Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(4.dp)) {
                            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                                Text("Mailx", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold, color = scheme.onSurface)
                                MailxPillBadge("Rust Core", semantics.relayContainer, semantics.onRelayContainer)
                            }
                            Text("Your inbox. Your privacy.", style = MaterialTheme.typography.titleSmall, color = scheme.onSurface)
                            Text("Private alias management, PGP forwarding & local tracker inspection", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                        }
                    }
                }

                MailxCard(radius = 20.dp, containerColor = scheme.surfaceContainerLow, contentPadding = PaddingValues(18.dp), spacing = 12.dp) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Text("Instance & Authentication", style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        Surface(
                            onClick = {
                                val cb = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                                val clip = cb.primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.trim().orEmpty()
                                if (clip.isNotEmpty()) onAccessKeyChange(clip)
                                onLoginModeChange("access_key")
                            },
                            shape = RoundedCornerShape(10.dp), color = scheme.surfaceContainerHigh, border = BorderStroke(0.75.dp, scheme.outlineVariant)
                        ) {
                            Row(Modifier.padding(horizontal = 10.dp, vertical = 6.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(5.dp)) {
                                Icon(MailxIcons.ClipboardPaste, null, tint = scheme.primary, modifier = Modifier.size(14.dp))
                                Text("Paste Key", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                            }
                        }
                    }

                    MailxSegmentedControl(listOf("Email & Password", "Access Key"), if (isCredentialsMode) 0 else 1, { onLoginModeChange(if (it == 0) "credentials" else "access_key") })
                    MailxSegmentedControl(listOf("Official (api.mailx.net)", "Self-Hosted"), if (isOfficial) 0 else 1, {
                        if (it == 0) onBaseUrlChange("https://api.mailx.net") else if (isOfficial) onBaseUrlChange("https://")
                    }, compact = true)

                    AnimatedVisibility(visible = !isOfficial) {
                        OutlinedTextField(
                            value = authState.baseUrl, onValueChange = onBaseUrlChange, label = { Text("Self-Hosted Server URL") },
                            leadingIcon = { Icon(MailxIcons.Server, null) }, singleLine = true, shape = RoundedCornerShape(16.dp), colors = cleanFieldColors,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Next), modifier = Modifier.fillMaxWidth()
                        )
                    }

                    if (isCredentialsMode) {
                        OutlinedTextField(
                            value = authState.emailInput, onValueChange = onEmailChange, label = { Text("Account Email") },
                            leadingIcon = { Icon(MailxIcons.Mail, null) }, singleLine = true, shape = RoundedCornerShape(16.dp), colors = cleanFieldColors,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email, imeAction = ImeAction.Next), modifier = Modifier.fillMaxWidth()
                        )
                        OutlinedTextField(
                            value = authState.passwordInput, onValueChange = onPasswordChange, label = { Text("Password") },
                            leadingIcon = { Icon(MailxIcons.Lock, null) },
                            trailingIcon = { IconButton(onClick = { showSecret = !showSecret }) { Icon(if (showSecret) MailxIcons.EyeOff else MailxIcons.Eye, "Toggle password") } },
                            visualTransformation = if (showSecret) VisualTransformation.None else PasswordVisualTransformation(),
                            singleLine = true, shape = RoundedCornerShape(16.dp), colors = cleanFieldColors,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, imeAction = ImeAction.Done),
                            keyboardActions = KeyboardActions(onDone = { if (!authState.isLoading) onConnectWithCredentials() }),
                            modifier = Modifier.fillMaxWidth()
                        )
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                            TextButton(onClick = { showResetPasswordDialog = true }, contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp)) {
                                Text("Forgot Password?", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.primary)
                            }
                        }
                    } else {
                        OutlinedTextField(
                            value = authState.accessKeyInput, onValueChange = onAccessKeyChange, label = { Text("Access Key") },
                            leadingIcon = { Icon(MailxIcons.KeyRound, null) },
                            trailingIcon = { IconButton(onClick = { showSecret = !showSecret }) { Icon(if (showSecret) MailxIcons.EyeOff else MailxIcons.Eye, "Toggle key") } },
                            visualTransformation = if (showSecret) VisualTransformation.None else PasswordVisualTransformation(),
                            singleLine = true, shape = RoundedCornerShape(16.dp), colors = cleanFieldColors, modifier = Modifier.fillMaxWidth()
                        )
                    }

                    if (!authState.totpRequired) {
                        authState.errorMessage?.let { err ->
                            Surface(shape = RoundedCornerShape(16.dp), color = scheme.errorContainer, modifier = Modifier.fillMaxWidth()) {
                                Text(err, color = scheme.onErrorContainer, style = MaterialTheme.typography.bodySmall, modifier = Modifier.padding(12.dp))
                            }
                        }
                    }

                    MailxPrimaryButton(
                        text = if (authState.isLoading && !authState.totpRequired) "Signing in..." else "Sign In",
                        icon = MailxIcons.ShieldCheck, enabled = !authState.isLoading,
                        onClick = { if (isCredentialsMode) onConnectWithCredentials() else onConnectWithAccessKey() },
                        modifier = Modifier.fillMaxWidth(), height = 50.dp
                    )
                    if (isCredentialsMode) {
                        MailxTonalButton("Sign in with Passkey", { onConnectWithPasskey(context) }, Modifier.fillMaxWidth(), MailxIcons.Passkey, !authState.isLoading, semantics.relay, 48.dp)
                    }
                }

                MailxCard(radius = 16.dp, containerColor = scheme.surfaceContainerLow, contentPadding = PaddingValues(horizontal = 14.dp, vertical = 12.dp)) {
                    Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceBetween, verticalAlignment = Alignment.CenterVertically) {
                        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                            Icon(MailxIcons.Globe, null, tint = semantics.relay, modifier = Modifier.size(16.dp))
                            Text(authState.baseUrl.ifBlank { "https://api.mailx.net" }, fontSize = 12.sp, color = scheme.onSurfaceVariant)
                        }
                        Text("Zero-knowledge memory drop", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = semantics.forwarded)
                    }
                }
            }
        }
    }

    if (authState.totpRequired) {
        val otpFocus = remember { FocusRequester() }
        LaunchedEffect(Unit) { runCatching { otpFocus.requestFocus() } }
        MailxModernDialog(
            title = "2FA Verification", subtitle = "Enter the 6-digit code from your authenticator app to finish signing in.",
            icon = MailxIcons.ShieldCheck, confirmText = if (authState.isLoading) "Verifying..." else "Verify",
            confirmEnabled = !authState.isLoading && authState.otpInput.trim().length == 6,
            onConfirm = onConnectWithCredentials, onDismiss = { if (!authState.isLoading) onDismissTotp() }
        ) {
            OutlinedTextField(
                value = authState.otpInput, onValueChange = { onOtpChange(it.filter(Char::isDigit).take(6)) },
                label = { Text("6-Digit 2FA Code") }, leadingIcon = { Icon(MailxIcons.KeyRound, null) },
                trailingIcon = {
                    IconButton(onClick = {
                        val cb = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        val digits = cb.primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.filter(Char::isDigit)?.take(6).orEmpty()
                        if (digits.isNotEmpty()) onOtpChange(digits)
                    }) { Icon(MailxIcons.ClipboardPaste, "Paste 2FA code") }
                },
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.NumberPassword, imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { if (!authState.isLoading && authState.otpInput.trim().length == 6) onConnectWithCredentials() }),
                singleLine = true, shape = RoundedCornerShape(16.dp), colors = cleanFieldColors,
                modifier = Modifier.fillMaxWidth().focusRequester(otpFocus)
            )
            authState.errorMessage?.let { err ->
                Surface(shape = RoundedCornerShape(14.dp), color = scheme.errorContainer, modifier = Modifier.fillMaxWidth()) {
                    Text(err, color = scheme.onErrorContainer, style = MaterialTheme.typography.bodySmall, modifier = Modifier.padding(12.dp))
                }
            }
        }
    }

    if (showResetPasswordDialog) {
        var resetStep by remember { mutableIntStateOf(0) }
        var resetEmail by remember { mutableStateOf(authState.emailInput) }
        var resetToken by remember { mutableStateOf("") }
        var newPw by remember { mutableStateOf("") }
        MailxModernDialog(
            title = "Reset Password",
            subtitle = if (resetStep == 0) "Enter your account email to receive a password reset token." else "Enter the 32-character reset token and choose a new password (12+ chars).",
            icon = MailxIcons.Lock, confirmText = if (resetStep == 0) "Send Code" else "Update Password",
            confirmEnabled = if (resetStep == 0) resetEmail.contains("@") else (resetToken.length == 32 && newPw.length >= 12),
            onConfirm = {
                if (resetStep == 0) { onInitiatePasswordReset(resetEmail.trim()); resetStep = 1 }
                else { showResetPasswordDialog = false; onConfirmPasswordReset(resetToken, newPw) }
            },
            dismissText = "Close", onDismiss = { showResetPasswordDialog = false }
        ) {
            MailxSegmentedControl(listOf("1. Request Code", "2. Set Password"), resetStep, { resetStep = it }, compact = true)
            if (resetStep == 0) MailxInputField(resetEmail, { resetEmail = it }, label = "Email Address")
            else {
                MailxInputField(resetToken, { resetToken = it.trim() }, label = "Reset Token (32 chars)")
                MailxInputField(newPw, { newPw = it }, label = "New Password", isPassword = true)
            }
        }
    }
}
