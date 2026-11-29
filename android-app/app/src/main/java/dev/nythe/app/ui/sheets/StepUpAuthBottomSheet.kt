package dev.nythe.app.ui.sheets

import android.content.Context
import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import dev.nythe.app.core.uniffi.uniffiPresentStepUpPrompt
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.StepUpPendingAction
import dev.nythe.app.ui.theme.NytheIcons

@Composable
fun StepUpAuthBottomSheet(
    pendingAction: StepUpPendingAction,
    hasPassword: Boolean,
    hasPasskeys: Boolean,
    onVerifyPassword: (String) -> Unit,
    onVerifyPasskey: (Context) -> Unit,
    onDismiss: () -> Unit
) {
    val context = LocalContext.current
    var password by remember { mutableStateOf("") }
    var showPassword by remember { mutableStateOf(false) }
    val prompt = remember(pendingAction, hasPassword, hasPasskeys) {
        when (pendingAction) {
            is StepUpPendingAction.ChangeEmail -> uniffiPresentStepUpPrompt("change_email", pendingAction.newEmail, hasPassword, hasPasskeys)
            StepUpPendingAction.RequestDeleteAccount -> uniffiPresentStepUpPrompt("delete_account", "", hasPassword, hasPasskeys)
        }
    }

    NytheSheetScaffold(prompt.title, prompt.subtitle, onDismiss = onDismiss) {
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            if (prompt.showPasskeyCta) {
                NythePrimaryButton("Verify with Passkey", { onVerifyPasskey(context) }, Modifier.fillMaxWidth(), NytheIcons.Key)
            }
            if (hasPassword) {
                if (prompt.showPasswordOrDivider) {
                    Text("Or confirm with your account password", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
                NytheInputField(
                    password, { password = it }, label = "Current password", isPassword = !showPassword,
                    trailingIcon = {
                        IconButton(onClick = { showPassword = !showPassword }) {
                            Icon(if (showPassword) NytheIcons.EyeOff else NytheIcons.Eye, if (showPassword) "Hide password" else "Show password")
                        }
                    }
                )
                if (prompt.passwordButtonPrimary) {
                    NythePrimaryButton("Verify with Password", { onVerifyPassword(password) }, Modifier.fillMaxWidth(), NytheIcons.Lock, password.isNotEmpty())
                } else {
                    NytheTonalButton("Verify with Password", { onVerifyPassword(password) }, Modifier.fillMaxWidth(), NytheIcons.Lock, password.isNotEmpty())
                }
            }
            Spacer(Modifier.height(4.dp))
        }
    }
}
