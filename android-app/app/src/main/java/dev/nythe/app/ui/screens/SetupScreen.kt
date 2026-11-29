package dev.nythe.app.ui.screens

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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.AuthUiState
import dev.nythe.app.ui.theme.LocalNytheSemanticColors
import dev.nythe.app.ui.theme.NytheIcons

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun SetupScreen(
    authState: AuthUiState,
    onBaseUrlChange: (String) -> Unit,
    onUseCustomServerChange: (Boolean) -> Unit,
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
    val semantics = LocalNytheSemanticColors.current
    var showSecret by remember { mutableStateOf(false) }
    var showResetPasswordDialog by remember { mutableStateOf(false) }
    val isCredentialsMode = authState.loginMode == "credentials"
    val cleanFieldColors = nytheTextFieldColors()

    CompositionLocalProvider(LocalAutofillHighlightColor provides Color.Transparent) {
        Box(
            Modifier
                .fillMaxSize()
                .background(scheme.background)
                .windowInsetsPadding(WindowInsets.safeDrawing)
        ) {
            Column(
                modifier = Modifier
                    .fillMaxSize()
                    .verticalScroll(rememberScrollState())
                    .padding(horizontal = 20.dp, vertical = 28.dp),
                verticalArrangement = Arrangement.spacedBy(20.dp, Alignment.CenterVertically),
                horizontalAlignment = Alignment.CenterHorizontally
            ) {
                NytheBrandEmblem(size = 64.dp)

                NytheCard(
                    radius = 20.dp,
                    containerColor = scheme.surfaceContainerLow,
                    contentPadding = PaddingValues(18.dp),
                    spacing = 12.dp
                ) {
                    Row(
                        Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Text(
                            "Sign In",
                            style = MaterialTheme.typography.titleMedium,
                            fontWeight = FontWeight.SemiBold,
                            color = scheme.onSurface
                        )
                        Surface(
                            onClick = {
                                val cb = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                                val clip = cb.primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.trim().orEmpty()
                                if (clip.isNotEmpty()) onAccessKeyChange(clip)
                                onLoginModeChange("access_key")
                            },
                            shape = RoundedCornerShape(10.dp),
                            color = scheme.surfaceContainerHigh,
                            border = BorderStroke(0.75.dp, scheme.outlineVariant)
                        ) {
                            Row(
                                Modifier.padding(horizontal = 10.dp, vertical = 6.dp),
                                verticalAlignment = Alignment.CenterVertically,
                                horizontalArrangement = Arrangement.spacedBy(5.dp)
                            ) {
                                Icon(NytheIcons.ClipboardPaste, null, tint = scheme.primary, modifier = Modifier.size(14.dp))
                                Text("Paste Key", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                            }
                        }
                    }

                    NytheSegmentedControl(
                        listOf("Email & Password", "Access Key"),
                        if (isCredentialsMode) 0 else 1,
                        { onLoginModeChange(if (it == 0) "credentials" else "access_key") }
                    )

                    if (isCredentialsMode) {
                        OutlinedTextField(
                            value = authState.emailInput,
                            onValueChange = onEmailChange,
                            label = { Text("Account Email") },
                            leadingIcon = { Icon(NytheIcons.Mail, null) },
                            singleLine = true,
                            shape = RoundedCornerShape(16.dp),
                            colors = cleanFieldColors,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Email, imeAction = ImeAction.Next),
                            modifier = Modifier.fillMaxWidth()
                        )
                        OutlinedTextField(
                            value = authState.passwordInput,
                            onValueChange = onPasswordChange,
                            label = { Text("Password") },
                            leadingIcon = { Icon(NytheIcons.Lock, null) },
                            trailingIcon = {
                                IconButton(onClick = { showSecret = !showSecret }) {
                                    Icon(if (showSecret) NytheIcons.EyeOff else NytheIcons.Eye, "Toggle password")
                                }
                            },
                            visualTransformation = if (showSecret) VisualTransformation.None else PasswordVisualTransformation(),
                            singleLine = true,
                            shape = RoundedCornerShape(16.dp),
                            colors = cleanFieldColors,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Password, imeAction = ImeAction.Done),
                            keyboardActions = KeyboardActions(onDone = { if (!authState.isLoading) onConnectWithCredentials() }),
                            modifier = Modifier.fillMaxWidth()
                        )
                        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.End) {
                            TextButton(
                                onClick = { showResetPasswordDialog = true },
                                contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp)
                            ) {
                                Text("Forgot Password?", fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.primary)
                            }
                        }
                    } else {
                        OutlinedTextField(
                            value = authState.accessKeyInput,
                            onValueChange = onAccessKeyChange,
                            label = { Text("Access Key") },
                            leadingIcon = { Icon(NytheIcons.KeyRound, null) },
                            trailingIcon = {
                                IconButton(onClick = { showSecret = !showSecret }) {
                                    Icon(if (showSecret) NytheIcons.EyeOff else NytheIcons.Eye, "Toggle key")
                                }
                            },
                            visualTransformation = if (showSecret) VisualTransformation.None else PasswordVisualTransformation(),
                            singleLine = true,
                            shape = RoundedCornerShape(16.dp),
                            colors = cleanFieldColors,
                            modifier = Modifier.fillMaxWidth()
                        )
                    }

                    if (!authState.totpRequired) {
                        authState.errorMessage?.let { err ->
                            Surface(
                                shape = RoundedCornerShape(16.dp),
                                color = scheme.errorContainer,
                                modifier = Modifier.fillMaxWidth()
                            ) {
                                Text(
                                    err,
                                    color = scheme.onErrorContainer,
                                    style = MaterialTheme.typography.bodySmall,
                                    modifier = Modifier.padding(12.dp)
                                )
                            }
                        }
                    }

                    NythePrimaryButton(
                        text = if (authState.isLoading && !authState.totpRequired) "Signing in..." else "Sign In",
                        icon = NytheIcons.ShieldCheck,
                        enabled = !authState.isLoading,
                        onClick = { if (isCredentialsMode) onConnectWithCredentials() else onConnectWithAccessKey() },
                        modifier = Modifier.fillMaxWidth(),
                        height = 50.dp
                    )
                    if (isCredentialsMode) {
                        NytheTonalButton(
                            "Sign in with Passkey",
                            { onConnectWithPasskey(context) },
                            Modifier.fillMaxWidth(),
                            NytheIcons.Passkey,
                            !authState.isLoading,
                            semantics.relay,
                            48.dp
                        )
                    }

                    HorizontalDivider(color = scheme.outlineVariant.copy(alpha = 0.6f))

                    Row(
                        modifier = Modifier.fillMaxWidth(),
                        horizontalArrangement = Arrangement.SpaceBetween,
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Row(
                            verticalAlignment = Alignment.CenterVertically,
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            modifier = Modifier.weight(1f)
                        ) {
                            Icon(NytheIcons.Server, null, tint = scheme.onSurfaceVariant, modifier = Modifier.size(16.dp))
                            Text(
                                "Use self-hosted server",
                                style = MaterialTheme.typography.bodySmall,
                                color = scheme.onSurfaceVariant
                            )
                        }
                        Switch(
                            checked = authState.useCustomServer,
                            onCheckedChange = onUseCustomServerChange,
                            colors = nytheSwitchColors()
                        )
                    }

                    AnimatedVisibility(visible = authState.useCustomServer) {
                        OutlinedTextField(
                            value = authState.baseUrl,
                            onValueChange = onBaseUrlChange,
                            label = { Text("Self-Hosted Server URL") },
                            placeholder = { Text("https://api.example.com") },
                            leadingIcon = { Icon(NytheIcons.Globe, null) },
                            singleLine = true,
                            shape = RoundedCornerShape(16.dp),
                            colors = cleanFieldColors,
                            keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.Uri, imeAction = ImeAction.Done),
                            modifier = Modifier.fillMaxWidth()
                        )
                    }
                }

                Text(
                    "Nythe · Independent open-source email alias client",
                    style = MaterialTheme.typography.bodySmall,
                    color = scheme.onSurfaceVariant,
                    textAlign = TextAlign.Center
                )
            }
        }
    }

    if (authState.totpRequired) {
        val otpFocus = remember { FocusRequester() }
        LaunchedEffect(Unit) { runCatching { otpFocus.requestFocus() } }
        NytheModernDialog(
            title = "2FA Verification",
            subtitle = "Enter the 6-digit code from your authenticator app to finish signing in.",
            icon = NytheIcons.ShieldCheck,
            confirmText = if (authState.isLoading) "Verifying..." else "Verify",
            confirmEnabled = !authState.isLoading && authState.otpInput.trim().length == 6,
            onConfirm = onConnectWithCredentials,
            onDismiss = { if (!authState.isLoading) onDismissTotp() }
        ) {
            OutlinedTextField(
                value = authState.otpInput,
                onValueChange = { onOtpChange(it.filter(Char::isDigit).take(6)) },
                label = { Text("6-Digit 2FA Code") },
                leadingIcon = { Icon(NytheIcons.KeyRound, null) },
                trailingIcon = {
                    IconButton(onClick = {
                        val cb = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                        val digits = cb.primaryClip?.getItemAt(0)?.coerceToText(context)?.toString()?.filter(Char::isDigit)?.take(6).orEmpty()
                        if (digits.isNotEmpty()) onOtpChange(digits)
                    }) { Icon(NytheIcons.ClipboardPaste, "Paste 2FA code") }
                },
                keyboardOptions = KeyboardOptions(keyboardType = KeyboardType.NumberPassword, imeAction = ImeAction.Done),
                keyboardActions = KeyboardActions(onDone = { if (!authState.isLoading && authState.otpInput.trim().length == 6) onConnectWithCredentials() }),
                singleLine = true,
                shape = RoundedCornerShape(16.dp),
                colors = cleanFieldColors,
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
        NytheModernDialog(
            title = "Reset Password",
            subtitle = if (resetStep == 0) "Enter your account email to receive a password reset token." else "Enter the 32-character reset token and choose a new password (12+ chars).",
            icon = NytheIcons.Lock,
            confirmText = if (resetStep == 0) "Send Code" else "Update Password",
            confirmEnabled = if (resetStep == 0) resetEmail.contains("@") else (resetToken.length == 32 && newPw.length >= 12),
            onConfirm = {
                if (resetStep == 0) { onInitiatePasswordReset(resetEmail.trim()); resetStep = 1 }
                else { showResetPasswordDialog = false; onConfirmPasswordReset(resetToken, newPw) }
            },
            dismissText = "Close",
            onDismiss = { showResetPasswordDialog = false }
        ) {
            NytheSegmentedControl(listOf("1. Request Code", "2. Set Password"), resetStep, { resetStep = it }, compact = true)
            if (resetStep == 0) NytheInputField(resetEmail, { resetEmail = it }, label = "Email Address")
            else {
                NytheInputField(resetToken, { resetToken = it.trim() }, label = "Reset Token (32 chars)")
                NytheInputField(newPw, { newPw = it }, label = "New Password", isPassword = true)
            }
        }
    }
}
