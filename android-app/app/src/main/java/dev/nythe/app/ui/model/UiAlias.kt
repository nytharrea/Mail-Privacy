package dev.nythe.app.ui.model

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.widget.Toast
import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.vector.ImageVector
import dev.nythe.app.core.uniffi.AccessKeyRecord
import dev.nythe.app.core.uniffi.AccountDefaultsRecord
import dev.nythe.app.core.uniffi.AliasDetailRecord
import dev.nythe.app.core.uniffi.AnnouncementRecord
import dev.nythe.app.core.uniffi.BlocklistRecord
import dev.nythe.app.core.uniffi.CustomDomainRecord
import dev.nythe.app.core.uniffi.DailyTelemetryPoint
import dev.nythe.app.core.uniffi.DiagnosticLogRecord
import dev.nythe.app.core.uniffi.DnsCheckRecord
import dev.nythe.app.core.uniffi.DnsConfigRecord
import dev.nythe.app.core.uniffi.FilterSnapshotRecord
import dev.nythe.app.core.uniffi.PasskeyRecord
import dev.nythe.app.core.uniffi.RecipientRecord
import dev.nythe.app.core.uniffi.RuleActionRecord
import dev.nythe.app.core.uniffi.RuleConditionRecord
import dev.nythe.app.core.uniffi.RuleRecord
import dev.nythe.app.core.uniffi.ThemePreferencesRecord
import dev.nythe.app.core.uniffi.UserAccountRecord
import dev.nythe.app.core.uniffi.UserStatsRecord
import dev.nythe.app.core.uniffi.WildcardDomainInfoRecord
import dev.nythe.app.core.uniffi.uniffiActionLabel
import dev.nythe.app.core.uniffi.uniffiConditionLabel
import dev.nythe.app.core.uniffi.uniffiFormatAliasTypeLabel
import dev.nythe.app.core.uniffi.uniffiFormatIsoDateShort
import dev.nythe.app.core.uniffi.uniffiMatchLabel
import dev.nythe.app.core.uniffi.uniffiNatoPhoneticPairs
import dev.nythe.app.core.uniffi.uniffiRuleCatalog
import dev.nythe.app.core.uniffi.uniffiUnsubscribeLabel
import dev.nythe.app.ui.theme.NytheAccentPalette
import dev.nythe.app.ui.theme.NytheIcons

// Canonical domain models are owned by Rust and exported across UniFFI.
typealias UiAlias = AliasDetailRecord
typealias UiRecipient = RecipientRecord
typealias UiCustomDomain = CustomDomainRecord
typealias UiDnsConfig = DnsConfigRecord
typealias UiDnsCheckResult = DnsCheckRecord
typealias UiWildcardDomainInfo = WildcardDomainInfoRecord
typealias UiBlocklistItem = BlocklistRecord
typealias UiRuleCondition = RuleConditionRecord
typealias UiRuleAction = RuleActionRecord
typealias UiRule = RuleRecord
typealias UiDailyStatPoint = DailyTelemetryPoint
typealias UiUserStats = UserStatsRecord
typealias UiDiagnosticLog = DiagnosticLogRecord
typealias UiAccessKey = AccessKeyRecord
typealias UiPasskeyCredential = PasskeyRecord
typealias UiUserAccount = UserAccountRecord
typealias UiAnnouncement = AnnouncementRecord
typealias DefaultsUiState = AccountDefaultsRecord
typealias FilterUiState = FilterSnapshotRecord

val UiAlias.localPart: String get() = name.substringBefore("@")
val UiAlias.domainPart: String get() = name.substringAfter("@", "mailx.net")
val UiAlias.totalActivity: Int get() = forwards + blocks + replies + sends
val UiAlias.isPaused: Boolean get() = pausedUntil.isNotBlank() && pausedUntil != "null"

val UiBlocklistItem.type: String get() = itemType
val UiRuleCondition.type: String get() = conditionType
val UiRuleCondition.match: String get() = matchType
val UiRuleAction.type: String get() = actionType

val UiDailyStatPoint.total: Int get() = (forwards + replies + sends + blocks).toInt()
val UiUserStats.sevenDayLabels: List<String> get() = dailyPoints.map { it.label }
val UiUserStats.sevenDayForwards: List<Int> get() = dailyPoints.map { it.forwards.toInt() }
val UiUserStats.sevenDayBlocks: List<Int> get() = dailyPoints.map { it.blocks.toInt() }

val ThemePreferencesRecord.accentPalette: NytheAccentPalette
    get() = NytheAccentPalette.fromKey(accentPaletteKey)

val ThemePreferencesRecord.aliasNoteColor: dev.nythe.app.ui.theme.NytheAliasNoteColor
    get() = dev.nythe.app.ui.theme.NytheAliasNoteColor.fromKey(aliasNoteColorKey)

val ThemePreferencesRecord.appIcon: dev.nythe.app.ui.theme.NytheAppIcon
    get() = dev.nythe.app.ui.theme.NytheAppIcon.fromKey(appIconKey)

typealias ThemeUiState = ThemePreferencesRecord

enum class MainNavTab(val label: String, val icon: ImageVector, val selectedIcon: ImageVector) {
    ALIASES("Aliases", NytheIcons.AtSign, NytheIcons.AtSignSelected),
    HOME("Overview", NytheIcons.LayoutDashboard, NytheIcons.LayoutDashboardSelected),
    RECIPIENTS("Recipients", NytheIcons.Inbox, NytheIcons.InboxSelected),
    RULES("Rules", NytheIcons.SlidersHorizontal, NytheIcons.SlidersHorizontalSelected),
    SETTINGS("Settings", NytheIcons.Settings, NytheIcons.SettingsSelected)
}

enum class AliasSortField(val key: String, val label: String) {
    CREATED_AT("created_at", "Date Created"),
    UPDATED_AT("updated_at", "Date Updated"),
    NAME("name", "Email Address (A-Z)"),
    FORWARDS("forwards", "Forwarded Count"),
    BLOCKS("blocks", "Blocked Count"),
    REPLIES("replies", "Replied Count"),
    SENDS("sends", "Sent Count");

    companion object {
        fun fromKey(key: String): AliasSortField = entries.find { it.key == key } ?: CREATED_AT
    }
}

val FilterUiState.sortFieldEnum: AliasSortField get() = AliasSortField.fromKey(sortField)

@Immutable
data class AuthUiState(
    val isLoggedIn: Boolean = false,
    val isWebSession: Boolean = false,
    val baseUrl: String = "",
    val useCustomServer: Boolean = false,
    val loginMode: String = "credentials",
    val emailInput: String = "",
    val passwordInput: String = "",
    val otpInput: String = "",
    val totpRequired: Boolean = false,
    val accessKeyInput: String = "",
    val isLoading: Boolean = false,
    val errorMessage: String? = null
)

@Immutable
sealed interface StepUpPendingAction {
    data class ChangeEmail(val newEmail: String) : StepUpPendingAction
    data object RequestDeleteAccount : StepUpPendingAction
}

@Immutable
sealed interface ActiveSheet {
    data object None : ActiveSheet
    data object CreateAlias : ActiveSheet
    data object FilterOptions : ActiveSheet
    data object ProfileMenu : ActiveSheet
    data object DiagnosticsSheet : ActiveSheet
    data object AccountSheet : ActiveSheet
    data object AnnouncementsSheet : ActiveSheet
    data class TrackersReportSheet(val initialUrl: String = "") : ActiveSheet
    data class ManageAlias(val aliasId: String) : ActiveSheet
    data class WildcardGen(val alias: UiAlias) : ActiveSheet
    data class ReverseSend(val initialAlias: String) : ActiveSheet
    data class StepUpAuth(val action: StepUpPendingAction) : ActiveSheet
    data class ConfirmDelete(val alias: UiAlias) : ActiveSheet
    data object ConfirmLogout : ActiveSheet
}

object NytheRuleCatalog {
    private val spec by lazy { uniffiRuleCatalog() }
    val conditionTypes: List<Pair<String, String>> get() = spec.conditionTypes.map { it.key to it.label }
    val booleanConditionTypes: Set<String> get() = spec.booleanConditionTypes.toSet()
    val matchTypes: List<Pair<String, String>> get() = spec.matchTypes.map { it.key to it.label }
    val actionTypes: List<Pair<String, String>> get() = spec.actionTypes.map { it.key to it.label }
    val textValueActions: Set<String> get() = spec.textValueActions.toSet()
    val unsubscribeBehaviours: List<Pair<Int, String>> get() = spec.unsubscribeBehaviours.map { it.code to it.label }

    fun conditionLabel(key: String): String = uniffiConditionLabel(key)
    fun matchLabel(key: String): String = uniffiMatchLabel(key)
    fun actionLabel(key: String): String = uniffiActionLabel(key)
    fun unsubscribeLabel(code: Int): String = uniffiUnsubscribeLabel(code)
}

object NatoPhoneticHelper {
    fun toPhoneticPairs(email: String): List<Pair<String, String>> =
        uniffiNatoPhoneticPairs(email).map { it.symbol to it.word }
}

fun formatIsoDateShort(raw: String): String = uniffiFormatIsoDateShort(raw)

fun formatAliasTypeLabel(formatKey: String): String = uniffiFormatAliasTypeLabel(formatKey)

fun copyToClipboard(context: Context, label: String, text: String, toastMessage: String? = null, showToast: Boolean = true) {
    val cb = context.getSystemService(Context.CLIPBOARD_SERVICE) as ClipboardManager
    cb.setPrimaryClip(ClipData.newPlainText(label, text))
    if (showToast) Toast.makeText(context, toastMessage ?: "Copied to clipboard", Toast.LENGTH_SHORT).show()
}
