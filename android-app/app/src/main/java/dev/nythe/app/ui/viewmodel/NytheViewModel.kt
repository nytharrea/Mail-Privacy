package dev.nythe.app.ui.viewmodel

import android.content.Context
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import dev.nythe.app.core.AndroidSecureStoreAdapter
import dev.nythe.app.core.PasskeyManager
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.ActionOutcomeRecord
import dev.nythe.app.core.uniffi.AppSnapshotRecord
import dev.nythe.app.core.uniffi.NytheAppEngine
import dev.nythe.app.core.uniffi.Route
import dev.nythe.app.core.uniffi.Sheet
import dev.nythe.app.core.uniffi.uniffiDefaultAccessKeyExpiryDays
import dev.nythe.app.core.uniffi.uniffiIsDefaultApiBaseUrl
import dev.nythe.app.core.uniffi.uniffiPlanSheetOpen
import dev.nythe.app.core.uniffi.uniffiPlanTabEntrySync
import dev.nythe.app.core.uniffi.uniffiResolveAuthBaseUrl
import dev.nythe.app.ui.model.ActiveSheet
import dev.nythe.app.ui.model.AliasSortField
import dev.nythe.app.ui.model.AuthUiState
import dev.nythe.app.ui.model.MainNavTab
import dev.nythe.app.ui.model.StepUpPendingAction
import dev.nythe.app.ui.model.UiAlias
import dev.nythe.app.ui.model.UiCustomDomain
import dev.nythe.app.ui.model.UiRecipient
import dev.nythe.app.ui.model.UiRule
import dev.nythe.app.ui.model.UiRuleAction
import dev.nythe.app.ui.model.UiRuleCondition
import dev.nythe.app.ui.theme.NytheAccentPalette
import org.json.JSONObject

/**
 * Thin Android ViewModel observer over the Rust-owned `NytheAppEngine`.
 *
 * All state transitions, API pagination, optimistic mutations, token rotation,
 * step-up `80001` detection, and preference persistence run in Rust (`nythe-runtime::store`).
 * Every engine call runs on `Dispatchers.IO` so the UI thread never blocks on network sync locks.
 */
class NytheViewModel(val prefs: SecurePrefsManager) : ViewModel() {

    private val engine = NytheAppEngine().apply {
        attachSecureStore(AndroidSecureStoreAdapter(prefs))
    }

    private val _snapshot = MutableStateFlow(engine.snapshot())
    val snapshot: StateFlow<AppSnapshotRecord> = _snapshot.asStateFlow()

    private val _selectedTab = MutableStateFlow(MainNavTab.ALIASES)
    val selectedTab: StateFlow<MainNavTab> = _selectedTab.asStateFlow()

    private val _canGoBack = MutableStateFlow(false)
    val canGoBack: StateFlow<Boolean> = _canGoBack.asStateFlow()

    private val _authState = MutableStateFlow(AuthUiState())
    val authState: StateFlow<AuthUiState> = _authState.asStateFlow()

    private val _activeSheet = MutableStateFlow<ActiveSheet>(ActiveSheet.None)
    val activeSheet: StateFlow<ActiveSheet> = _activeSheet.asStateFlow()

    private val _isLoading = MutableStateFlow(false)
    val isLoading: StateFlow<Boolean> = _isLoading.asStateFlow()

    private val _isQuickCreating = MutableStateFlow(false)
    val isQuickCreating: StateFlow<Boolean> = _isQuickCreating.asStateFlow()

    private val _toastEvents = MutableSharedFlow<String>(extraBufferCapacity = 8)
    val toastEvents: SharedFlow<String> = _toastEvents.asSharedFlow()

    private fun emitToast(message: String) {
        val clean = message.trim()
        if (clean.isNotEmpty()) _toastEvents.tryEmit(clean)
    }

    private var refreshAllJob: Job? = null
    private var searchJob: Job? = null

    init {
        viewModelScope.launch {
            val snap = withContext(Dispatchers.IO) { engine.hydrate() }
            applySnapshot(snap, syncNavigation = true)
            if (snap.shell.authenticated) refreshAllData(showIndicator = false)
        }
    }

    fun rehydrateAfterRestore() {
        viewModelScope.launch {
            val snap = withContext(Dispatchers.IO) { engine.hydrate() }
            applySnapshot(snap, syncNavigation = true)
            if (snap.shell.authenticated) refreshAllData(showIndicator = false)
        }
    }

    override fun onCleared() {
        super.onCleared()
        engine.close()
    }

    private fun applySnapshot(snap: AppSnapshotRecord, syncNavigation: Boolean = false) {
        _snapshot.value = snap
        if (syncNavigation) {
            _selectedTab.value = snap.shell.route.toTab()
            _canGoBack.value = snap.shell.canGoBack
            if (snap.shell.sheet == null && _activeSheet.value !is ActiveSheet.None) {
                _activeSheet.value = ActiveSheet.None
            }
        }
        val snapHasCustomServer = snap.baseUrl.isNotBlank() && !uniffiIsDefaultApiBaseUrl(snap.baseUrl)
        _authState.update {
            it.copy(
                isLoggedIn = snap.shell.authenticated,
                isWebSession = snap.isWebSession,
                useCustomServer = if (snapHasCustomServer) true else it.useCustomServer,
                baseUrl = if (snapHasCustomServer) snap.baseUrl else it.baseUrl
            )
        }
    }

    private fun applyOutcome(
        outcome: ActionOutcomeRecord,
        silentError: Boolean = false,
        onStepUp: (() -> StepUpPendingAction)? = null
    ) {
        applySnapshot(outcome.snapshot)
        if (outcome.requiresStepUp && onStepUp != null) {
            openSheet(ActiveSheet.StepUpAuth(onStepUp()))
            return
        }
        outcome.toast?.takeIf { it.isNotBlank() }?.let(::emitToast)
        if (!outcome.ok && !silentError) {
            outcome.error?.takeIf { it.isNotBlank() }?.let(::emitToast)
        }
    }

    private fun runEngine(
        showLoading: Boolean = false,
        silentError: Boolean = false,
        onStepUp: (() -> StepUpPendingAction)? = null,
        onDone: (ActionOutcomeRecord) -> Unit = {},
        block: () -> ActionOutcomeRecord
    ) {
        viewModelScope.launch {
            if (showLoading) _isLoading.value = true
            val outcome = try {
                withContext(Dispatchers.IO) { block() }
            } finally {
                if (showLoading) _isLoading.value = false
            }
            applyOutcome(outcome, silentError = silentError, onStepUp = onStepUp)
            onDone(outcome)
        }
    }

    fun selectTab(tab: MainNavTab) {
        if (_selectedTab.value == tab && _activeSheet.value is ActiveSheet.None) return
        _selectedTab.value = tab
        _activeSheet.value = ActiveSheet.None
        _canGoBack.value = tab != MainNavTab.ALIASES
        onTabEntered(tab)
        viewModelScope.launch {
            val snap = withContext(Dispatchers.IO) { runCatching { engine.navigate(tab.toRoute()) }.getOrNull() }
            if (snap != null) applySnapshot(snap)
        }
    }

    fun navigateBack() {
        if (_activeSheet.value !is ActiveSheet.None) {
            closeSheet()
            return
        }
        if (_selectedTab.value != MainNavTab.ALIASES) {
            _selectedTab.value = MainNavTab.ALIASES
            _canGoBack.value = false
            viewModelScope.launch {
                val snap = withContext(Dispatchers.IO) { runCatching { engine.back() }.getOrNull() }
                if (snap != null) applySnapshot(snap)
            }
        }
    }

    private fun dispatchSyncActions(actions: List<String>) = actions.forEach {
        when (it) {
            "stats" -> fetchUserStats()
            "recipients" -> fetchRecipients()
            "domains" -> fetchDomains()
            "rules" -> fetchRules()
            "blocklist" -> fetchBlocklist()
            "diagnostics" -> fetchDiagnosticLogs()
            "account" -> fetchAccountAndSubscription()
            "announcements" -> fetchAnnouncements()
        }
    }

    private fun onTabEntered(tab: MainNavTab) {
        if (refreshAllJob?.isActive == true) return
        val snap = _snapshot.value
        dispatchSyncActions(
            uniffiPlanTabEntrySync(
                tab.toRoute(),
                snap.shell.authenticated,
                snap.isWebSession,
                snap.userStats.dailyPoints.isNotEmpty(),
                snap.recipients.isNotEmpty(),
                snap.customDomains.isNotEmpty(),
                snap.rules.isNotEmpty(),
                snap.blocklist.isNotEmpty()
            )
        )
    }

    fun openSheet(sheet: ActiveSheet) {
        val rustSheet = sheet.toSheet() ?: return closeSheet()
        val snap = _snapshot.value
        val plan = uniffiPlanSheetOpen(rustSheet, snap.isWebSession, snap.customDomains.isNotEmpty())
        if (!plan.allowed) {
            plan.blockedToast?.let { emitToast(it) }
            return
        }
        _activeSheet.value = sheet
        _canGoBack.value = true
        viewModelScope.launch {
            val outcome = withContext(Dispatchers.IO) { engine.openSheet(rustSheet) }
            applySnapshot(outcome.snapshot)
            if (!outcome.ok) {
                _activeSheet.value = ActiveSheet.None
                _canGoBack.value = _selectedTab.value != MainNavTab.ALIASES
                outcome.toast?.let { emitToast(it) }
                return@launch
            }
            dispatchSyncActions(plan.syncActions)
        }
    }

    fun openTrackersReportDeepLink(rawUrl: String) {
        val trimmed = rawUrl.trim()
        if (trimmed.isBlank()) return
        openSheet(ActiveSheet.TrackersReportSheet(initialUrl = trimmed))
    }

    fun closeSheet() {
        _activeSheet.value = ActiveSheet.None
        _canGoBack.value = _selectedTab.value != MainNavTab.ALIASES
        viewModelScope.launch {
            val snap = withContext(Dispatchers.IO) { engine.closeSheet() }
            applySnapshot(snap)
        }
    }

    fun updateBaseUrl(url: String) = _authState.update { it.copy(baseUrl = url, errorMessage = null) }
    fun updateUseCustomServer(enabled: Boolean) = _authState.update {
        it.copy(
            useCustomServer = enabled,
            baseUrl = if (enabled) it.baseUrl else "",
            errorMessage = null
        )
    }
    fun updateLoginMode(mode: String) = _authState.update { it.copy(loginMode = mode, errorMessage = null, totpRequired = false, otpInput = "") }
    fun updateEmailInput(email: String) = _authState.update { it.copy(emailInput = email, errorMessage = null) }
    fun updatePasswordInput(password: String) = _authState.update { it.copy(passwordInput = password, errorMessage = null) }
    fun updateOtpInput(otp: String) = _authState.update { it.copy(otpInput = otp, errorMessage = null) }
    fun dismissTotpDialog() = _authState.update { it.copy(totpRequired = false, otpInput = "", errorMessage = null) }
    fun updateAccessKeyInput(key: String) = _authState.update { it.copy(accessKeyInput = key, errorMessage = null) }

    private fun resolvedAuthBaseUrl(a: AuthUiState): String =
        uniffiResolveAuthBaseUrl(a.useCustomServer, a.baseUrl)

    fun connectWithCredentials() {
        val a = _authState.value
        val targetUrl = resolvedAuthBaseUrl(a)
        _authState.update { it.copy(isLoading = true, errorMessage = null) }
        viewModelScope.launch {
            val outcome = withContext(Dispatchers.IO) {
                engine.loginWithPassword(targetUrl, a.emailInput, a.passwordInput, a.otpInput)
            }
            applySnapshot(outcome.snapshot, syncNavigation = outcome.ok)
            if (outcome.ok) {
                _authState.update { it.copy(isLoading = false, passwordInput = "", otpInput = "", totpRequired = false, errorMessage = null) }
                refreshAllData(showIndicator = true)
            } else {
                _authState.update {
                    it.copy(
                        isLoading = false,
                        totpRequired = outcome.requiresTotp || it.totpRequired,
                        errorMessage = if (outcome.requiresTotp) null else outcome.error
                    )
                }
            }
        }
    }

    fun connectWithAccessKey() {
        val a = _authState.value
        val targetUrl = resolvedAuthBaseUrl(a)
        _authState.update { it.copy(isLoading = true, errorMessage = null) }
        viewModelScope.launch {
            val outcome = withContext(Dispatchers.IO) {
                engine.loginWithAccessKey(targetUrl, a.accessKeyInput)
            }
            applySnapshot(outcome.snapshot, syncNavigation = outcome.ok)
            if (outcome.ok) {
                _authState.update { it.copy(isLoading = false, accessKeyInput = "", errorMessage = null) }
                refreshAllData(showIndicator = true)
            } else {
                _authState.update { it.copy(isLoading = false, errorMessage = outcome.error) }
            }
        }
    }

    fun connectWithPasskey(activityContext: Context) {
        val a = _authState.value
        val targetUrl = resolvedAuthBaseUrl(a)
        _authState.update { it.copy(isLoading = true, errorMessage = null) }
        viewModelScope.launch {
            val begin = withContext(Dispatchers.IO) { engine.passkeyLoginBegin(targetUrl, a.emailInput) }
            if (!begin.ok) {
                _authState.update { it.copy(isLoading = false, errorMessage = begin.error ?: "Passkey login unavailable") }
                return@launch
            }
            val assertion = PasskeyManager.requestPasskeyAssertion(activityContext, JSONObject(begin.optionsJson))
            val credJson = assertion.getOrElse { err ->
                _authState.update { it.copy(isLoading = false, errorMessage = err.message ?: "Passkey cancelled") }
                return@launch
            }
            val outcome = withContext(Dispatchers.IO) {
                engine.passkeyLoginFinish(targetUrl, begin.ceremonyCookie, credJson, begin.discoverable, a.emailInput)
            }
            applySnapshot(outcome.snapshot, syncNavigation = outcome.ok)
            if (outcome.ok) {
                _authState.update { it.copy(isLoading = false, errorMessage = null) }
                refreshAllData(showIndicator = true)
            } else {
                _authState.update { it.copy(isLoading = false, errorMessage = outcome.error) }
            }
        }
    }

    fun registerPasskeyCredential(activityContext: Context) {
        viewModelScope.launch {
            val begin = withContext(Dispatchers.IO) { engine.passkeyRegisterBegin() }
            if (!begin.ok) {
                emitToast(begin.error ?: "Could not start passkey registration")
                return@launch
            }
            val created = PasskeyManager.createPasskeyCredential(activityContext, JSONObject(begin.optionsJson))
            val regJson = created.getOrElse { err ->
                emitToast(err.message ?: "Passkey creation cancelled")
                return@launch
            }
            val outcome = withContext(Dispatchers.IO) { engine.passkeyRegisterFinish(begin.ceremonyCookie, regJson) }
            applyOutcome(outcome)
        }
    }

    fun performStepUpWithPassword(password: String, pendingAction: StepUpPendingAction) =
        runEngine(onDone = { if (it.ok) { closeSheet(); executePendingStepUpAction(pendingAction) } }) {
            engine.stepUpPassword(password)
        }

    fun performStepUpWithPasskey(activityContext: Context, pendingAction: StepUpPendingAction) {
        viewModelScope.launch {
            val begin = withContext(Dispatchers.IO) { engine.stepUpPasskeyBegin() }
            if (!begin.ok) {
                emitToast(begin.error ?: "Could not start passkey verification")
                return@launch
            }
            val assertion = PasskeyManager.requestPasskeyAssertion(activityContext, JSONObject(begin.optionsJson))
            val credJson = assertion.getOrElse { err ->
                emitToast(err.message ?: "Passkey verification cancelled")
                return@launch
            }
            val outcome = withContext(Dispatchers.IO) { engine.stepUpPasskeyFinish(begin.ceremonyCookie, credJson) }
            applyOutcome(outcome)
            if (outcome.ok) {
                closeSheet()
                executePendingStepUpAction(pendingAction)
            }
        }
    }

    private fun executePendingStepUpAction(action: StepUpPendingAction) = when (action) {
        is StepUpPendingAction.ChangeEmail -> changeAccountEmail(action.newEmail, "")
        StepUpPendingAction.RequestDeleteAccount -> requestAccountDeletion("")
    }

    fun initiatePasswordReset(email: String) = runEngine { engine.initiatePasswordReset(resolvedAuthBaseUrl(_authState.value), email) }
    fun confirmPasswordReset(otp: String, newPassword: String) = runEngine { engine.confirmPasswordReset(resolvedAuthBaseUrl(_authState.value), otp, newPassword) }

    /**
     * Stages network sync as independent short lock steps so the Rust `AppStore` mutex is
     * released between endpoints and user interactions stay responsive immediately after launch.
     */
    fun refreshAllData(showIndicator: Boolean = true) {
        refreshAllJob?.cancel()
        refreshAllJob = viewModelScope.launch {
            if (showIndicator) _isLoading.value = true
            val aliasesRes = try {
                withContext(Dispatchers.IO) { engine.refreshAliases() }
            } finally {
                if (showIndicator) _isLoading.value = false
            }
            applyOutcome(aliasesRes, silentError = !showIndicator)

            val defaultsRes = withContext(Dispatchers.IO) { engine.syncServerDefaults() }
            applyOutcome(defaultsRes, silentError = true)

            if (_snapshot.value.isWebSession) {
                val webSteps: List<() -> ActionOutcomeRecord> = listOf(
                    { engine.fetchUserStats() },
                    { engine.fetchRecipients() },
                    { engine.fetchDomains() },
                    { engine.fetchRules() },
                    { engine.fetchBlocklist() },
                    { engine.fetchAccountAndSubscription() },
                    { engine.fetchAnnouncements() }
                )
                for (step in webSteps) {
                    if (!_snapshot.value.shell.authenticated) break
                    val outcome = withContext(Dispatchers.IO) { step() }
                    applyOutcome(outcome, silentError = true)
                }
            }
        }
    }

    fun refreshAliases(showIndicator: Boolean = true) = runEngine(showLoading = showIndicator) { engine.refreshAliases() }
    fun syncServerDefaults(silent: Boolean = false) = runEngine(silentError = silent) { engine.syncServerDefaults() }

    fun updateSearchQuery(query: String) {
        _snapshot.update { it.copy(filter = it.filter.copy(searchQuery = query)) }
        searchJob?.cancel()
        searchJob = viewModelScope.launch {
            val snap = withContext(Dispatchers.IO) { engine.updateSearchQuery(query) }
            applySnapshot(snap)
        }
    }

    fun selectFilterChip(chipKey: String) {
        _snapshot.update { it.copy(filter = it.filter.copy(selectedChip = chipKey)) }
        viewModelScope.launch {
            val upd = withContext(Dispatchers.IO) { engine.selectFilterChip(chipKey) }
            applySnapshot(upd.snapshot)
            if (upd.needsServerRefetch) refreshAliases(showIndicator = true)
        }
    }

    fun navigateToFilteredAliases(chipKey: String) {
        selectTab(MainNavTab.ALIASES)
        selectFilterChip(chipKey)
    }

    fun applyFilterOptions(selectedChip: String, sortField: AliasSortField, sortDescending: Boolean, pinnedFirst: Boolean) {
        closeSheet()
        viewModelScope.launch {
            val upd = withContext(Dispatchers.IO) {
                engine.applyFilterOptions(selectedChip, sortField.key, sortDescending, pinnedFirst)
            }
            applySnapshot(upd.snapshot)
            if (upd.needsServerRefetch) refreshAliases(showIndicator = true)
        }
    }

    fun resetFilterOptions() {
        closeSheet()
        viewModelScope.launch {
            val upd = withContext(Dispatchers.IO) { engine.resetFilterOptions() }
            applySnapshot(upd.snapshot)
            if (upd.needsServerRefetch) refreshAliases(showIndicator = true)
        }
    }

    fun updateDefaultDomain(domain: String) = runEngine { engine.setDefaultDomain(domain) }
    fun updateDefaultRecipient(recipient: String) = runEngine { engine.setDefaultRecipient(recipient) }
    fun updateDefaultFormat(format: String) = runEngine { engine.setDefaultFormat(format) }
    fun updateDefaultFromName(fromName: String) = runEngine { engine.setDefaultFromName(fromName) }
    fun updateIncludeRelayHeader(includeHeader: Boolean) = runEngine { engine.setRemoveHeader(!includeHeader) }
    fun updateBlockTrackers(block: Boolean) = runEngine { engine.setBlockTrackers(block) }
    fun updateUnsubscribeBehaviour(behaviour: Int) = runEngine { engine.setUnsubscribeBehaviour(behaviour) }
    fun updateLogIssues(enable: Boolean) = runEngine { engine.setLogIssues(enable) }

    fun updateDarkModeMode(mode: Int) = updateTheme(darkMode = mode)
    fun toggleDynamicColor(enabled: Boolean) = updateTheme(dynamicColor = enabled)
    fun toggleAmoledDark(enabled: Boolean) = updateTheme(amoledDark = enabled)
    fun updateAccentPalette(palette: NytheAccentPalette) = updateTheme(dynamicColor = false, accentPalette = palette.key)
    fun updateAliasNoteColor(color: dev.nythe.app.ui.theme.NytheAliasNoteColor) = updateTheme(aliasNoteColor = color.key)
    fun updateAppIcon(icon: dev.nythe.app.ui.theme.NytheAppIcon) =
        updateTheme(appIcon = icon.key)
    fun toggleExpressiveMotion(enabled: Boolean) = updateTheme(expressiveMotion = enabled)
    fun toggleReducedMotion(enabled: Boolean) = updateTheme(reducedMotion = enabled)

    fun updateBlockScreenshots(enabled: Boolean) {
        viewModelScope.launch {
            val snap = withContext(Dispatchers.IO) { engine.setBlockScreenshots(enabled) }
            applySnapshot(snap)
        }
    }

    fun updateAliasSearchEnabled(enabled: Boolean) {
        viewModelScope.launch {
            val snap = withContext(Dispatchers.IO) { engine.setAliasSearchEnabled(enabled) }
            applySnapshot(snap)
        }
    }

    private fun updateTheme(
        darkMode: Int? = null,
        dynamicColor: Boolean? = null,
        amoledDark: Boolean? = null,
        accentPalette: String? = null,
        aliasNoteColor: String? = null,
        startTab: String? = null,
        appIcon: String? = null,
        expressiveMotion: Boolean? = null,
        reducedMotion: Boolean? = null
    ) {
        viewModelScope.launch {
            val snap = withContext(Dispatchers.IO) {
                engine.updateThemePref(darkMode, dynamicColor, amoledDark, accentPalette, aliasNoteColor, startTab, appIcon, expressiveMotion, reducedMotion)
            }
            applySnapshot(snap)
        }
    }

    fun fetchWildcardDomainInfo(domainParam: String) = runEngine(silentError = true) { engine.fetchWildcardDomainInfo(domainParam) }

    fun createQuickAlias(description: String = "", onCreated: (String) -> Unit) {
        if (_isQuickCreating.value) return
        _isQuickCreating.value = true
        viewModelScope.launch {
            val outcome = withContext(Dispatchers.IO) { engine.createQuickAlias(description) }
            _isQuickCreating.value = false
            if (outcome.ok && outcome.createdText.isNotBlank()) {
                applySnapshot(outcome.snapshot)
                onCreated(outcome.createdText)
            } else {
                applyOutcome(outcome)
            }
        }
    }

    fun createAlias(requestJson: String, onFinished: () -> Unit = {}, onCreated: (String) -> Unit) =
        runEngine(onDone = {
            onFinished()
            if (it.ok) { closeSheet(); if (it.createdText.isNotBlank()) onCreated(it.createdText) }
        }) {
            engine.createAlias(requestJson)
        }

    fun toggleAliasEnabled(alias: UiAlias, newEnabled: Boolean) = runEngine { engine.toggleAliasEnabled(alias.id, newEnabled) }
    fun toggleAliasPinned(alias: UiAlias, newPinned: Boolean) = runEngine { engine.toggleAliasPinned(alias.id, newPinned) }
    fun updateAliasMetadata(alias: UiAlias, description: String, fromName: String, recipients: String) =
        runEngine { engine.updateAliasMetadata(alias.id, description, fromName, recipients) }
    fun pauseAlias(aliasId: String, value: Int, unit: String) = runEngine { engine.pauseAlias(aliasId, value, unit) }
    fun unpauseAlias(aliasId: String) = runEngine { engine.unpauseAlias(aliasId) }
    fun restoreAlias(alias: UiAlias) = runEngine(onDone = { if (it.ok) closeSheet() }) { engine.restoreAlias(alias.id) }
    fun forgetAlias(alias: UiAlias) = runEngine(onDone = { if (it.ok) closeSheet() }) { engine.forgetAlias(alias.id) }
    fun deleteAliasConfirmed(alias: UiAlias) = runEngine(onDone = { if (it.ok) closeSheet() }) { engine.deleteAlias(alias.id) }

    fun bulkSetAliasesEnabled(ids: List<String>, enabled: Boolean) = runEngine { engine.bulkAliasesAction("bulk_enable", ids, enabled) }
    fun bulkSetAliasesPinned(ids: List<String>, pinned: Boolean) = runEngine { engine.bulkAliasesAction("bulk_pin", ids, pinned) }
    fun bulkDeleteAliases(ids: List<String>) = runEngine { engine.bulkAliasesAction("bulk_delete", ids, false) }
    fun bulkRestoreAliases(ids: List<String>) = runEngine { engine.bulkAliasesAction("bulk_restore", ids, false) }
    fun bulkForgetAliases(ids: List<String>) = runEngine { engine.bulkAliasesAction("bulk_forget", ids, false) }

    fun fetchRecipients() = runEngine(silentError = true) { engine.fetchRecipients() }
    fun addRecipient(email: String, onDone: (Boolean) -> Unit = {}) = runEngine(onDone = { onDone(it.ok) }) { engine.addRecipient(email) }
    fun sendRecipientOtp(recipientId: String) = runEngine { engine.sendRecipientOtp(recipientId) }
    fun verifyRecipientOtp(recipientId: String, otp: String, onDone: (Boolean) -> Unit = {}) = runEngine(onDone = { onDone(it.ok) }) { engine.verifyRecipientOtp(recipientId, otp) }
    fun updateRecipientPgp(recipient: UiRecipient, pgpKey: String, pgpEnabled: Boolean, pgpInline: Boolean) =
        runEngine { engine.updateRecipientPgp(recipient.id, pgpKey, pgpEnabled, pgpInline) }
    fun deleteRecipient(recipientId: String, fallbackRecipients: String) = runEngine { engine.deleteRecipient(recipientId, fallbackRecipients) }

    fun fetchDomains() = runEngine(silentError = true) { engine.fetchDomains() }
    fun addCustomDomain(domainName: String, onCreated: (UiCustomDomain?) -> Unit = {}) =
        runEngine(onDone = { o ->
            onCreated(if (o.ok) o.snapshot.customDomains.find { it.id == o.createdText } else null)
        }) { engine.addCustomDomain(domainName) }
    fun verifyDomainDns(domainId: String) = runEngine { engine.verifyDomainDns(domainId) }
    fun updateCustomDomain(
        domain: UiCustomDomain,
        description: String,
        recipient: String,
        fromName: String,
        enabled: Boolean,
        catchAll: Boolean,
        createAlias: Boolean
    ) = runEngine { engine.updateCustomDomain(domain.id, description, recipient, fromName, enabled, catchAll, createAlias) }
    fun deleteCustomDomain(domainId: String) = runEngine { engine.deleteCustomDomain(domainId) }

    fun fetchBlocklist() = runEngine(silentError = true) { engine.fetchBlocklist() }
    fun addBlocklistItem(type: String, value: String) = runEngine { engine.addBlocklistItem(type, value) }
    fun deleteBlocklistItem(id: String) = runEngine { engine.deleteBlocklistItem(id) }

    fun fetchRules() = runEngine(silentError = true) { engine.fetchRules() }
    fun saveRule(
        ruleId: String?,
        name: String,
        operator: String,
        forwards: Boolean,
        replies: Boolean,
        sends: Boolean,
        conditions: List<UiRuleCondition>,
        actions: List<UiRuleAction>,
        active: Boolean
    ) = runEngine { engine.saveRule(ruleId, name, operator, conditions, actions, forwards, replies, sends, active) }
    fun toggleRuleActive(rule: UiRule, active: Boolean) = runEngine { engine.toggleRuleActive(rule.id, active) }
    fun moveRuleOrder(ruleId: String, moveUp: Boolean) = runEngine { engine.moveRuleOrder(ruleId, moveUp) }
    fun deleteRule(ruleId: String) = runEngine { engine.deleteRule(ruleId) }

    fun fetchUserStats() = runEngine(silentError = true) { engine.fetchUserStats() }
    fun checkServerHealth(onFinished: () -> Unit = {}) = runEngine(onDone = { onFinished() }) { engine.checkServerHealth() }
    fun fetchDiagnosticLogs() = runEngine(silentError = true) { engine.fetchDiagnosticLogs() }
    fun fetchBounceLogFile(logId: String, onLoaded: (String) -> Unit) =
        runEngine(onDone = { if (it.ok) onLoaded(it.createdText) }) { engine.fetchBounceLogFile(logId) }
    fun deleteAllDiagnosticLogs() = runEngine { engine.deleteAllDiagnosticLogs() }

    fun fetchAccountAndSubscription() = runEngine(silentError = true) { engine.fetchAccountAndSubscription() }
    fun fetchAnnouncements() = runEngine(silentError = true) { engine.fetchAnnouncements() }
    fun sendAccountVerificationOtp() = runEngine { engine.sendAccountOtp() }
    fun verifyAccountEmailOtp(otp: String) = runEngine { engine.verifyAccountOtp(otp) }
    fun deletePasskeyCredential(credentialId: String) = runEngine { engine.deletePasskey(credentialId) }
    fun changeAccountPassword(oldPassword: String, newPassword: String) = runEngine { engine.changePassword(oldPassword, newPassword) }
    fun changeAccountEmail(newEmail: String, currentPassword: String = "") =
        runEngine(onStepUp = { StepUpPendingAction.ChangeEmail(newEmail.trim()) }) { engine.changeEmailWithStepup(newEmail, currentPassword) }
    fun initiateTotpSetup() = runEngine { engine.initiateTotp() }
    fun confirmTotpSetup(otp: String) = runEngine { engine.confirmTotp(otp) }
    fun disableTotp(otp: String) = runEngine { engine.disableTotp(otp) }
    fun createAccessKey(name: String, expiresDays: Int?) = runEngine { engine.createAccessKey(name, expiresDays ?: uniffiDefaultAccessKeyExpiryDays()) }
    fun clearNewlyCreatedAccessKeyToken() {
        viewModelScope.launch {
            val snap = withContext(Dispatchers.IO) { engine.clearNewlyCreatedAccessKeyToken() }
            applySnapshot(snap)
        }
    }
    fun deleteAccessKey(id: String) = runEngine { engine.deleteAccessKey(id) }
    fun exportAliasesCsv(onCsvReady: (String) -> Unit) =
        runEngine(onDone = { if (it.ok && it.createdText.isNotBlank()) onCsvReady(it.createdText) }) { engine.exportAliasesCsv() }
    fun importAliasesFromCsvText(csvText: String) = runEngine { engine.importAliasesCsv(csvText) }
    fun requestAccountDeletion(currentPassword: String = "") =
        runEngine(onStepUp = { StepUpPendingAction.RequestDeleteAccount }) { engine.requestDeleteAccountWithStepup(currentPassword) }
    fun confirmAccountDeletion(otp: String) = runEngine(onDone = { if (it.ok) closeSheet() }) { engine.confirmDeleteAccount(otp) }
    fun logoutConfirmed() {
        refreshAllJob?.cancel()
        searchJob?.cancel()
        _activeSheet.value = ActiveSheet.None
        _selectedTab.value = MainNavTab.ALIASES
        _canGoBack.value = false
        runEngine(onDone = { applySnapshot(it.snapshot, syncNavigation = true) }) { engine.logout() }
    }
}

class NytheViewModelFactory(private val prefs: SecurePrefsManager) : ViewModelProvider.Factory {
    @Suppress("UNCHECKED_CAST")
    override fun <T : ViewModel> create(modelClass: Class<T>): T = NytheViewModel(prefs) as T
}

internal fun MainNavTab.toRoute(): Route = when (this) {
    MainNavTab.HOME -> Route.HOME
    MainNavTab.ALIASES -> Route.ALIASES
    MainNavTab.RECIPIENTS -> Route.RECIPIENTS
    MainNavTab.RULES -> Route.RULES
    MainNavTab.SETTINGS -> Route.SETTINGS
}

internal fun Route.toTab(): MainNavTab = when (this) {
    Route.HOME -> MainNavTab.HOME
    Route.ALIASES -> MainNavTab.ALIASES
    Route.RECIPIENTS -> MainNavTab.RECIPIENTS
    Route.RULES -> MainNavTab.RULES
    Route.SETTINGS -> MainNavTab.SETTINGS
}

private fun ActiveSheet.toSheet(): Sheet? = when (this) {
    ActiveSheet.None -> null
    ActiveSheet.CreateAlias -> Sheet.CREATE_ALIAS
    ActiveSheet.FilterOptions -> Sheet.FILTER_OPTIONS
    ActiveSheet.ProfileMenu -> Sheet.PROFILE_MENU
    ActiveSheet.DiagnosticsSheet -> Sheet.DIAGNOSTICS
    ActiveSheet.AccountSheet -> Sheet.ACCOUNT
    ActiveSheet.AnnouncementsSheet -> Sheet.ANNOUNCEMENTS
    is ActiveSheet.TrackersReportSheet -> Sheet.TRACKERS_REPORT
    is ActiveSheet.ManageAlias -> Sheet.MANAGE_ALIAS
    is ActiveSheet.WildcardGen -> Sheet.WILDCARD_GEN
    is ActiveSheet.ReverseSend -> Sheet.REVERSE_SEND
    is ActiveSheet.StepUpAuth -> Sheet.STEP_UP_AUTH
    is ActiveSheet.ConfirmDelete -> Sheet.CONFIRM_DELETE
    ActiveSheet.ConfirmLogout -> Sheet.CONFIRM_LOGOUT
}
