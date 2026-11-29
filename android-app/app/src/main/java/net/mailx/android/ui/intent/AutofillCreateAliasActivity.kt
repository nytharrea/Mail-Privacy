package net.mailx.android.ui.intent

import android.app.Activity
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.service.autofill.Dataset
import android.view.autofill.AutofillId
import android.view.autofill.AutofillManager
import android.view.autofill.AutofillValue
import android.widget.RemoteViews
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.lifecycle.lifecycleScope
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import net.mailx.android.R
import net.mailx.android.core.AndroidSecureStoreAdapter
import net.mailx.android.core.SecurePrefsManager
import net.mailx.android.core.uniffi.uniffiRunQuickAliasWorkflow
import net.mailx.android.widget.MailxWidgetUpdater

/** Thin Autofill authentication bridge invoking Rust's quick-alias workflow. */
class AutofillCreateAliasActivity : ComponentActivity() {

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val autofillIds = extractAutofillIds(intent)
        if (autofillIds.isEmpty()) {
            setResult(Activity.RESULT_CANCELED)
            finish()
            return
        }

        val serviceLabel = intent.getStringExtra(EXTRA_SERVICE_LABEL).orEmpty().trim()
        val hostOrPackage = intent.getStringExtra(EXTRA_HOST_OR_PACKAGE).orEmpty().trim()
        val description = serviceLabel.ifBlank { hostOrPackage.ifBlank { "Autofill" } }

        lifecycleScope.launch {
            try {
                val outcome = withContext(Dispatchers.IO) {
                    val port = AndroidSecureStoreAdapter(SecurePrefsManager(applicationContext))
                    uniffiRunQuickAliasWorkflow(port, description, "Autofill")
                }
                val createdAlias = outcome.aliasName.trim()
                if (!outcome.ok || createdAlias.isEmpty()) {
                    Toast.makeText(applicationContext, outcome.message, Toast.LENGTH_SHORT).show()
                    setResult(Activity.RESULT_CANCELED)
                    finish()
                    return@launch
                }

                runCatching {
                    val cb = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                    cb.setPrimaryClip(ClipData.newPlainText("Mailx Alias", createdAlias))
                }
                Toast.makeText(applicationContext, "Filled & copied: $createdAlias", Toast.LENGTH_SHORT).show()
                MailxWidgetUpdater.updateAll(applicationContext)

                val presentation = RemoteViews(packageName, R.layout.autofill_suggestion_item).apply {
                    setTextViewText(R.id.autofill_title, createdAlias)
                    setTextViewText(R.id.autofill_subtitle, serviceLabel.ifBlank { "New Mailx alias" })
                }
                val dsBuilder = Dataset.Builder(presentation)
                val fillValue = AutofillValue.forText(createdAlias)
                autofillIds.forEach { id -> dsBuilder.setValue(id, fillValue, presentation) }

                setResult(
                    Activity.RESULT_OK,
                    Intent().putExtra(AutofillManager.EXTRA_AUTHENTICATION_RESULT, dsBuilder.build())
                )
                finish()
            } catch (e: CancellationException) {
                throw e
            } catch (_: Throwable) {
                setResult(Activity.RESULT_CANCELED)
                finish()
            }
        }
    }

    @Suppress("DEPRECATION")
    private fun extractAutofillIds(intent: Intent?): List<AutofillId> {
        if (intent == null) return emptyList()
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            intent.getParcelableArrayListExtra(EXTRA_AUTOFILL_IDS, AutofillId::class.java).orEmpty()
        } else {
            intent.getParcelableArrayListExtra<AutofillId>(EXTRA_AUTOFILL_IDS).orEmpty()
        }
    }

    companion object {
        const val EXTRA_AUTOFILL_IDS = "net.mailx.android.autofill.EXTRA_AUTOFILL_IDS"
        const val EXTRA_SERVICE_LABEL = "net.mailx.android.autofill.EXTRA_SERVICE_LABEL"
        const val EXTRA_HOST_OR_PACKAGE = "net.mailx.android.autofill.EXTRA_HOST_OR_PACKAGE"
    }
}
