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
import net.mailx.android.core.MailxRustBridge
import net.mailx.android.core.SecurePrefsManager
import net.mailx.android.widget.MailxWidgetUpdater
import org.json.JSONArray

/**
 * Lightweight, non-exported authentication helper invoked by `MailxAutofillService` when the user
 * taps "New Mailx alias for <Service>". Creates a real server-backed alias via Rust core, updates
 * the encrypted cache, copies it to clipboard, and returns the filled `Dataset` to Android Autofill.
 */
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

        lifecycleScope.launch {
            try {
                val createdAlias = withContext(Dispatchers.IO) {
                    val prefs = SecurePrefsManager(applicationContext)
                    val stored = prefs.readDurableSnapshot()
                    val baseUrl = normalizeApiBaseUrl(stored.optString("base_url", ""))
                    val accessKey = stored.optString("access_key", "").trim()
                    val bearerToken = stored.optString("bearer_token", "").trim()
                    val defaultDomain = stored.optString("default_domain", "").trim().ifEmpty { "mailx.net" }
                    val defaultRecipient = stored.optString("default_recipient", "").trim()
                    val defaultFormat = stored.optString("default_format", "").trim().ifEmpty { "words" }
                    val cachedAliasesJson = stored.optString("cached_aliases", "")

                    if (bearerToken.isEmpty()) {
                        return@withContext null
                    }

                    val description = when {
                        serviceLabel.isNotBlank() -> serviceLabel
                        hostOrPackage.isNotBlank() -> hostOrPackage
                        else -> "Autofill"
                    }

                    val response = MailxRustBridge.createQuickAlias(
                        baseUrl = baseUrl,
                        accessKey = accessKey,
                        bearerToken = bearerToken,
                        domain = defaultDomain,
                        recipient = defaultRecipient,
                        aliasFormat = defaultFormat,
                        description = description
                    )

                    val updates = mutableMapOf<String, Any?>()
                    val refreshed = response.optString("refreshed_token", "").trim()
                    if (refreshed.isNotEmpty() && refreshed != bearerToken) {
                        updates["bearer_token"] = refreshed
                    }

                    if (!response.optBoolean("ok", false)) {
                        if (updates.isNotEmpty()) {
                            prefs.writeValuesAndPersist(updates)
                        }
                        return@withContext null
                    }

                    val data = response.optJSONObject("data")
                    val aliasObj = data?.optJSONObject("alias") ?: data
                    val aliasName = aliasObj?.optString("name", "").orEmpty().trim()
                    if (aliasObj != null && aliasName.isNotEmpty()) {
                        val currentArr = runCatching { JSONArray(cachedAliasesJson) }.getOrDefault(JSONArray())
                        val nextArr = JSONArray().apply {
                            put(aliasObj)
                            for (i in 0 until currentArr.length()) {
                                put(currentArr.get(i))
                            }
                        }
                        updates["cached_aliases"] = nextArr.toString()
                    }
                    if (updates.isNotEmpty()) {
                        prefs.writeValuesAndPersist(updates)
                    }
                    aliasName.takeIf { it.isNotEmpty() }
                }

                if (createdAlias.isNullOrBlank()) {
                    Toast.makeText(
                        applicationContext,
                        "Could not create Mailx alias. Check connection & sign-in.",
                        Toast.LENGTH_SHORT
                    ).show()
                    setResult(Activity.RESULT_CANCELED)
                    finish()
                    return@launch
                }

                runCatching {
                    val cb = getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
                    cb.setPrimaryClip(ClipData.newPlainText("Mailx Alias", createdAlias))
                }
                Toast.makeText(
                    applicationContext,
                    "Filled & copied: $createdAlias",
                    Toast.LENGTH_SHORT
                ).show()
                MailxWidgetUpdater.updateAll(applicationContext)

                val presentation = RemoteViews(packageName, R.layout.autofill_suggestion_item).apply {
                    setTextViewText(R.id.autofill_title, createdAlias)
                    setTextViewText(R.id.autofill_subtitle, serviceLabel.ifBlank { "New Mailx alias" })
                }
                val dsBuilder = Dataset.Builder(presentation)
                val fillValue = AutofillValue.forText(createdAlias)
                autofillIds.forEach { id ->
                    dsBuilder.setValue(id, fillValue, presentation)
                }

                val replyIntent = Intent().apply {
                    putExtra(AutofillManager.EXTRA_AUTHENTICATION_RESULT, dsBuilder.build())
                }
                setResult(Activity.RESULT_OK, replyIntent)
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

    private fun normalizeApiBaseUrl(raw: String): String {
        val trimmed = raw.trim().trimEnd('/')
        return when (trimmed.lowercase()) {
            "", "https://mailx.net", "https://www.mailx.net", "https://app.mailx.net" ->
                SecurePrefsManager.DEFAULT_API_BASE_URL
            else -> trimmed
        }
    }

    companion object {
        const val EXTRA_AUTOFILL_IDS = "net.mailx.android.autofill.EXTRA_AUTOFILL_IDS"
        const val EXTRA_SERVICE_LABEL = "net.mailx.android.autofill.EXTRA_SERVICE_LABEL"
        const val EXTRA_HOST_OR_PACKAGE = "net.mailx.android.autofill.EXTRA_HOST_OR_PACKAGE"
    }
}
