package net.mailx.android.ui.sheets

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
import net.mailx.android.ui.components.MailxPrimaryButton
import net.mailx.android.ui.components.MailxSheetScaffold
import net.mailx.android.ui.components.MailxTonalButton
import net.mailx.android.ui.components.mailxTextFieldColors
import net.mailx.android.ui.model.StepUpPendingAction
import net.mailx.android.ui.theme.MailxIcons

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

    MailxSheetScaffold(
        title = "Verify Your Identity",
        subtitle = subtitle,
        onDismiss = onDismiss
    ) {
        Column(
            modifier = Modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            if (hasPasskeys || !hasPassword) {
                MailxPrimaryButton(
                    text = "Verify with Passkey",
                    icon = MailxIcons.Key,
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
                                imageVector = if (showPassword) MailxIcons.EyeOff else MailxIcons.Eye,
                                contentDescription = if (showPassword) "Hide password" else "Show password"
                            )
                        }
                    },
                    shape = RoundedCornerShape(12.dp),
                    colors = mailxTextFieldColors(),
                    modifier = Modifier.fillMaxWidth()
                )
                if (hasPasskeys) {
                    MailxTonalButton(
                        text = "Verify with Password",
                        icon = MailxIcons.Lock,
                        enabled = password.isNotEmpty(),
                        onClick = { onVerifyPassword(password) },
                        modifier = Modifier.fillMaxWidth()
                    )
                } else {
                    MailxPrimaryButton(
                        text = "Verify with Password",
                        icon = MailxIcons.Lock,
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
