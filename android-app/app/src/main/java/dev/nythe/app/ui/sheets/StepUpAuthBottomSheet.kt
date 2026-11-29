package dev.nythe.app.ui.sheets

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.unit.dp
import dev.nythe.app.ui.components.NythePrimaryButton
import dev.nythe.app.ui.components.NytheSheetScaffold
import dev.nythe.app.ui.components.NytheTonalButton
import dev.nythe.app.ui.components.nytheTextFieldColors
import dev.nythe.app.ui.model.StepUpPendingAction
import dev.nythe.app.ui.theme.NytheIcons

@Composable
fun StepUpAuthBottomSheet(
    pendingAction: StepUpPendingAction,
    hasPassword: Boolean,
    hasPasskeys: Boolean,
    onVerifyPassword: (String) -> Unit,
    onVerifyPasskey: (android.content.Context) -> Unit,
    onDismiss: () -> Unit
) {
    val context = LocalContext.current
    var password by remember { mutableStateOf("") }
    var showPassword by remember { mutableStateOf(false) }

    val subtitle = when (pendingAction) {
        is StepUpPendingAction.ChangeEmail ->
            "Confirm your identity to update your primary email to ${pendingAction.newEmail}."
        StepUpPendingAction.RequestDeleteAccount ->
            "Confirm your identity before requesting account deletion."
    }

    NytheSheetScaffold(
        title = "Verify Your Identity",
        subtitle = subtitle,
        onDismiss = onDismiss
    ) {
        Column(
            modifier = Modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            if (hasPasskeys || !hasPassword) {
                NythePrimaryButton(
                    text = "Verify with Passkey",
                    icon = NytheIcons.Key,
                    onClick = { onVerifyPasskey(context) },
                    modifier = Modifier.fillMaxWidth()
                )
            }

            if (hasPassword) {
                if (hasPasskeys) {
                    Text(
                        text = "Or confirm with your account password",
                        style = MaterialTheme.typography.bodySmall,
                        color = MaterialTheme.colorScheme.onSurfaceVariant
                    )
                }
                OutlinedTextField(
                    value = password,
                    onValueChange = { password = it },
                    label = { Text("Current password") },
                    singleLine = true,
                    visualTransformation = if (showPassword) VisualTransformation.None else PasswordVisualTransformation(),
                    trailingIcon = {
                        IconButton(onClick = { showPassword = !showPassword }) {
                            Icon(
                                imageVector = if (showPassword) NytheIcons.EyeOff else NytheIcons.Eye,
                                contentDescription = if (showPassword) "Hide password" else "Show password"
                            )
                        }
                    },
                    shape = RoundedCornerShape(12.dp),
                    colors = nytheTextFieldColors(),
                    modifier = Modifier.fillMaxWidth()
                )
                if (hasPasskeys) {
                    NytheTonalButton(
                        text = "Verify with Password",
                        icon = NytheIcons.Lock,
                        enabled = password.isNotEmpty(),
                        onClick = { onVerifyPassword(password) },
                        modifier = Modifier.fillMaxWidth()
                    )
                } else {
                    NythePrimaryButton(
                        text = "Verify with Password",
                        icon = NytheIcons.Lock,
                        enabled = password.isNotEmpty(),
                        onClick = { onVerifyPassword(password) },
                        modifier = Modifier.fillMaxWidth()
                    )
                }
            }
            Spacer(modifier = Modifier.height(4.dp))
        }
    }
}
