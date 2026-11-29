package net.mailx.android.ui.model

import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.widget.Toast
import androidx.compose.runtime.Immutable
import androidx.compose.ui.graphics.vector.ImageVector
import net.mailx.android.core.uniffi.AccessKeyRecord
import net.mailx.android.core.uniffi.AccountDefaultsRecord
import net.mailx.android.core.uniffi.AliasDetailRecord
import net.mailx.android.core.uniffi.AnnouncementRecord
import net.mailx.android.core.uniffi.BlocklistRecord
import net.mailx.android.core.uniffi.CustomDomainRecord
import net.mailx.android.core.uniffi.DailyTelemetryPoint
import net.mailx.android.core.uniffi.DiagnosticLogRecord
import net.mailx.android.core.uniffi.DnsCheckRecord
import net.mailx.android.core.uniffi.DnsConfigRecord
import net.mailx.android.core.uniffi.FilterSnapshotRecord
import net.mailx.android.core.uniffi.PasskeyRecord
import net.mailx.android.core.uniffi.RecipientRecord
import net.mailx.android.core.uniffi.RuleActionRecord
import net.mailx.android.core.uniffi.RuleConditionRecord
import net.mailx.android.core.uniffi.RuleRecord
import net.mailx.android.core.uniffi.ThemePreferencesRecord
import net.mailx.android.core.uniffi.UserAccountRecord
import net.mailx.android.core.uniffi.UserStatsRecord
import net.mailx.android.core.uniffi.WildcardDomainInfoRecord
import net.mailx.android.core.uniffi.uniffiActionLabel
import net.mailx.android.core.uniffi.uniffiConditionLabel
import net.mailx.android.core.uniffi.uniffiFormatAliasTypeLabel
import net.mailx.android.core.uniffi.uniffiFormatIsoDateShort
import net.mailx.android.core.uniffi.uniffiMatchLabel
import net.mailx.android.core.uniffi.uniffiNatoPhoneticPairs
import net.mailx.android.core.uniffi.uniffiRuleCatalog
import net.mailx.android.core.uniffi.uniffiUnsubscribeLabel
import net.mailx.android.ui.theme.MailxAccentPalette
import net.mailx.android.ui.theme.MailxIcons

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

val ThemePreferencesRecord.accentPalette: MailxAccentPalette
    get() = MailxAccentPalette.fromKey(accentPaletteKey)

val ThemePreferencesRecord.aliasNoteColor: net.mailx.android.ui.theme.MailxAliasNoteColor
    get() = net.mailx.android.ui.theme.MailxAliasNoteColor.fromKey(aliasNoteColorKey)

val ThemePreferencesRecord.appIcon: net.mailx.android.ui.theme.MailxAppIcon
    get() = net.mailx.android.ui.theme.MailxAppIcon.fromKey(appIconKey)

typealias ThemeUiState = ThemePreferencesRecord

enum class MainNavTab(val label: String, val icon: ImageVector, val selectedIcon: ImageVector) {
    HOME("Overview", MailxIcons.LayoutDashboard, MailxIcons.LayoutDashboardSelected),
    ALIASES("Aliases", MailxIcons.AtSign, MailxIcons.AtSignSelected),
    RECIPIENTS("Recipients", MailxIcons.Inbox, MailxIcons.InboxSelected),
    RULES("Rules", MailxIcons.SlidersHorizontal, MailxIcons.SlidersHorizontalSelected),
    SETTINGS("Settings", MailxIcons.Settings, MailxIcons.SettingsSelected)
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
    val baseUrl: String = "https://api.mailx.net",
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

object MailxRuleCatalog {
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
