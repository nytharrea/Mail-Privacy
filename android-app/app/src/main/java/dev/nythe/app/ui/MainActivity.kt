@file:Suppress("OPT_IN_IS_NOT_ENABLED", "EXPERIMENTAL_IS_NOT_ENABLED", "UNNECESSARY_OPT_IN")

package dev.nythe.app.ui

import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.widget.Toast
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricPrompt
import androidx.compose.animation.*
import androidx.compose.animation.core.*
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.content.ContextCompat
import androidx.fragment.app.FragmentActivity
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.lifecycleScope
import androidx.lifecycle.viewmodel.compose.viewModel
import dev.nythe.app.core.NytheLauncherIconManager
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.SessionCapability
import dev.nythe.app.core.uniffi.uniffiActiveStandardAliasNames
import dev.nythe.app.core.uniffi.uniffiDeriveUserInitials
import dev.nythe.app.core.uniffi.uniffiParseIncomingLaunchIntent
import dev.nythe.app.core.uniffi.uniffiPresentCommandHub
import dev.nythe.app.core.uniffi.uniffiSplashChoreography
import dev.nythe.app.service.AliasSearchIndex
import dev.nythe.app.service.AliasWatchManager
import dev.nythe.app.service.AliasWatchWorker
import dev.nythe.app.ui.components.*
import dev.nythe.app.ui.model.*
import dev.nythe.app.ui.screens.*
import dev.nythe.app.ui.sheets.*
import dev.nythe.app.ui.theme.*
import dev.nythe.app.ui.viewmodel.NytheViewModel
import dev.nythe.app.ui.viewmodel.NytheViewModelFactory
import dev.nythe.app.widget.NytheWidgetUpdater
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

class MainActivity : FragmentActivity() {
    companion object { const val EXTRA_QUICK_CREATE_ALIAS = "dev.nythe.app.EXTRA_QUICK_CREATE_ALIAS" }

    private var appLocked by mutableStateOf(false)
    private var biometricEnabled by mutableStateOf(false)
    private var sessionConfigured by mutableStateOf(false)
    private var initialPrefsLoaded by mutableStateOf(false)
    private var splashDone by mutableStateOf(false)
    private var splashReplayToken by mutableIntStateOf(0)
    private var promptShowing = false
    private var externalDocumentFlow = false
    private var pendingAliasId by mutableStateOf<String?>(null)
    private var pendingTrackersUrl by mutableStateOf<String?>(null)
    private var pendingQuickCreate by mutableStateOf(false)
    private lateinit var securePrefs: SecurePrefsManager

    fun setExternalDocumentFlow(active: Boolean) { externalDocumentFlow = active }

    private fun handleIncomingIntent(intent: Intent?) {
        if (intent == null) return
        val route = uniffiParseIncomingLaunchIntent(
            intent.action.orEmpty(),
            intent.data?.toString().orEmpty(),
            intent.getStringExtra(Intent.EXTRA_TEXT).orEmpty(),
            intent.getStringExtra(AliasWatchWorker.EXTRA_WATCHED_ALIAS_ID).orEmpty(),
            intent.getBooleanExtra(EXTRA_QUICK_CREATE_ALIAS, false)
        )
        route.watchedAliasId?.let { pendingAliasId = it }
        route.trackersReportUrl?.let { pendingTrackersUrl = it }
        if (route.quickCreateAlias) pendingQuickCreate = true
    }

    private fun authenticate(afterSuccess: () -> Unit = { appLocked = false }) {
        if (promptShowing) return
        val auth = if (Build.VERSION.SDK_INT >= 30) BiometricManager.Authenticators.BIOMETRIC_STRONG or BiometricManager.Authenticators.DEVICE_CREDENTIAL else BiometricManager.Authenticators.BIOMETRIC_WEAK
        if (BiometricManager.from(this).canAuthenticate(auth) != BiometricManager.BIOMETRIC_SUCCESS) {
            Toast.makeText(this, "Set up biometrics or device screen lock first", Toast.LENGTH_LONG).show()
            return
        }
        promptShowing = true
        val prompt = BiometricPrompt(this, ContextCompat.getMainExecutor(this), object : BiometricPrompt.AuthenticationCallback() {
            override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) { promptShowing = false; afterSuccess() }
            override fun onAuthenticationError(errorCode: Int, errString: CharSequence) { promptShowing = false }
        })
        val info = BiometricPrompt.PromptInfo.Builder().setTitle("Unlock Nythe").setSubtitle("Confirm your identity to access private aliases").setAllowedAuthenticators(auth)
        if (Build.VERSION.SDK_INT < 30) info.setNegativeButtonText("Cancel")
        prompt.authenticate(info.build())
    }

    private fun changeBiometric(enabled: Boolean) = authenticate {
        lifecycleScope.launch {
            runCatching { securePrefs.writeValuesAndPersist(mapOf("biometric_enabled" to enabled)) }
                .onSuccess { biometricEnabled = enabled; appLocked = false }
                .onFailure { Toast.makeText(this@MainActivity, "Could not save app lock preference", Toast.LENGTH_LONG).show() }
        }
    }

    override fun onStop() { super.onStop(); if (biometricEnabled && sessionConfigured && !externalDocumentFlow) appLocked = true }
    override fun onResume() { super.onResume(); if (splashDone && appLocked && !promptShowing) window.decorView.post { if (appLocked) authenticate() } }
    override fun onNewIntent(intent: Intent) { super.onNewIntent(intent); setIntent(intent); handleIncomingIntent(intent) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        window.setFlags(
            android.view.WindowManager.LayoutParams.FLAG_SECURE,
            android.view.WindowManager.LayoutParams.FLAG_SECURE
        )
        if (Build.VERSION.SDK_INT >= 33) setRecentsScreenshotEnabled(false)
        handleIncomingIntent(intent)
        val prefs = SecurePrefsManager(this)
        securePrefs = prefs
        lifecycleScope.launch {
            prefs.dataFlow.collect { stored ->
                val bio = stored.optBoolean("biometric_enabled", false)
                val configured = stored.optString("bearer_token", "").trim().isNotEmpty()
                biometricEnabled = bio; sessionConfigured = configured
                if (!initialPrefsLoaded) { initialPrefsLoaded = true; appLocked = bio && configured } else if (!configured) appLocked = false
            }
        }
        lifecycleScope.launch {
            val enabled = withContext(Dispatchers.IO) {
                val watchEnabled = runCatching { prefs.readDurableSnapshot() }.getOrNull()?.optBoolean("alias_watch_enabled", false) == true
                val watched = if (watchEnabled) prefs.getWatchedAliasIdsDurable() else emptySet()
                AliasWatchWorker.schedule(this@MainActivity, watchEnabled && watched.isNotEmpty())
                watchEnabled
            }
            if (Build.VERSION.SDK_INT >= 33 && enabled && checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) != android.content.pm.PackageManager.PERMISSION_GRANTED) {
                requestPermissions(arrayOf(android.Manifest.permission.POST_NOTIFICATIONS), 3401)
            }
        }

        setContent {
            val vm: NytheViewModel = viewModel(factory = NytheViewModelFactory(prefs))
            val snap by vm.snapshot.collectAsStateWithLifecycle()
            val theme = snap.theme
            val activeIcon = theme.appIcon
            val useDark = when (theme.darkModeMode) { 1 -> true; 0 -> false; else -> isSystemInDarkTheme() }

            LaunchedEffect(snap.blockScreenshotsEnabled) {
                if (snap.blockScreenshotsEnabled) {
                    window.addFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE)
                } else {
                    window.clearFlags(android.view.WindowManager.LayoutParams.FLAG_SECURE)
                }
                if (Build.VERSION.SDK_INT >= 33) {
                    setRecentsScreenshotEnabled(!snap.blockScreenshotsEnabled)
                }
            }
            LaunchedEffect(snap.revision > 0uL, activeIcon) {
                if (snap.revision > 0uL) withContext(Dispatchers.IO) { NytheLauncherIconManager.applyAppIcon(this@MainActivity, activeIcon) }
            }
            LaunchedEffect(splashDone, appLocked, sessionConfigured) {
                if (splashDone && appLocked && sessionConfigured && !promptShowing) window.decorView.post { if (appLocked && !promptShowing) authenticate() }
            }

            NytheTheme(useDark, theme.dynamicColorEnabled, theme.amoledDarkEnabled, theme.accentPalette, theme.aliasNoteColor, activeIcon, theme.expressiveMotionEnabled, theme.reducedMotionEnabled) {
                Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
                    Box(Modifier.fillMaxSize()) {
                        if (initialPrefsLoaded) {
                            if (appLocked && sessionConfigured) VaultLockScreen(::authenticate)
                            else NytheAppScreen(
                                vm, biometricEnabled, ::changeBiometric,
                                { splashReplayToken += 1; splashDone = false },
                                pendingAliasId, { pendingAliasId = null },
                                pendingTrackersUrl, { pendingTrackersUrl = null },
                                pendingQuickCreate, { pendingQuickCreate = false }
                            )
                        }
                        AnimatedVisibility(!initialPrefsLoaded || !splashDone, enter = fadeIn(tween(120)), exit = fadeOut(tween(if (theme.reducedMotionEnabled) 0 else 220))) {
                            NytheLaunchScreen(activeIcon, theme.reducedMotionEnabled, splashReplayToken, initialPrefsLoaded) { splashDone = true }
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun NytheLaunchScreen(appIcon: NytheAppIcon, reducedMotion: Boolean, replayToken: Int, readyToExit: Boolean, onFinished: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    val choreo = remember { uniffiSplashChoreography() }
    val decel = remember { CubicBezierEasing(0.05f, 0.7f, 0.1f, 1.0f) }
    val currentOnFinished by rememberUpdatedState(onFinished)
    val isReplay = replayToken > 0
    val entryAnim = remember(replayToken) { Animatable(if (reducedMotion || !isReplay) 1f else 0f) }
    val slashAnim = remember(replayToken) { Animatable(if (reducedMotion) 1f else 0f) }
    val accentAnim = remember(replayToken) { Animatable(if (reducedMotion) 1f else 0f) }
    val pulseAnim = remember(replayToken) { Animatable(1f) }
    val wordmarkAnim = remember(replayToken) { Animatable(if (reducedMotion) 1f else 0f) }
    var animFinished by remember(replayToken) { mutableStateOf(false) }

    LaunchedEffect(replayToken, reducedMotion) {
        animFinished = false
        if (reducedMotion) {
            entryAnim.snapTo(1f); slashAnim.snapTo(1f); accentAnim.snapTo(1f); pulseAnim.snapTo(1f); wordmarkAnim.snapTo(1f)
            delay(choreo.reducedHoldMs.toLong())
        } else {
            if (isReplay) { entryAnim.animateTo(1f, tween(choreo.replayEntryMs.toInt(), easing = decel)); delay(choreo.replayGapMs.toLong()) }
            else delay(choreo.coldStartHoldMs.toLong())
            launch { delay(choreo.accentDelayMs.toLong()); accentAnim.animateTo(1f, tween(choreo.accentDurationMs.toInt(), easing = decel)) }
            launch {
                delay(choreo.pulseDelayMs.toLong())
                pulseAnim.animateTo(choreo.pulsePeakScale, tween(choreo.pulseUpMs.toInt(), easing = FastOutSlowInEasing))
                pulseAnim.animateTo(1f, tween(choreo.pulseDownMs.toInt(), easing = decel))
            }
            slashAnim.animateTo(1f, tween(choreo.slashDurationMs.toInt(), easing = decel))
            wordmarkAnim.animateTo(1f, tween(choreo.wordmarkDurationMs.toInt(), easing = decel))
            delay(choreo.exitHoldMs.toLong())
        }
        animFinished = true
    }
    LaunchedEffect(animFinished, readyToExit) { if (animFinished && readyToExit) currentOnFinished() }

    val iconScale = (0.84f + 0.16f * entryAnim.value) * pulseAnim.value
    Box(
        modifier = Modifier.fillMaxSize().background(scheme.background)
            .then(if (isReplay) Modifier.clickable(remember { MutableInteractionSource() }, null, onClick = onFinished) else Modifier),
        contentAlignment = Alignment.Center
    ) {
        Canvas(Modifier.size(224.dp).graphicsLayer { alpha = accentAnim.value * 0.22f }) {
            drawCircle(Brush.radialGradient(listOf(appIcon.darkSlash, Color.Transparent)), radius = size.minDimension / 2f)
        }
        NytheBrandEmblem(
            size = choreo.emblemSizeDp.dp, appIcon = appIcon, useDarkTile = true,
            slashProgress = slashAnim.value, accentProgress = accentAnim.value,
            modifier = Modifier.graphicsLayer { alpha = entryAnim.value; scaleX = iconScale; scaleY = iconScale }
        )
        Column(
            horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp),
            modifier = Modifier.align(Alignment.Center).offset(y = choreo.wordmarkOffsetDp.dp).graphicsLayer { alpha = wordmarkAnim.value; translationY = (1f - wordmarkAnim.value) * 12.dp.toPx() }
        ) {
            Text("Nythe", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.SemiBold, letterSpacing = 0.4.sp, color = scheme.onSurface)
            Text("Your inbox. Your privacy.", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
        }
    }
}

@Composable
private fun VaultLockScreen(onUnlock: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    val pulseScale = if (LocalReducedMotion.current) 1f else rememberInfiniteTransition(label = "vault").animateFloat(0.96f, 1.05f, infiniteRepeatable(tween(1800), RepeatMode.Reverse), label = "vs").value
    Box(Modifier.fillMaxSize().background(scheme.background).windowInsetsPadding(WindowInsets.safeDrawing).padding(24.dp), contentAlignment = Alignment.Center) {
        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(18.dp)) {
            Box(Modifier.size(132.dp), contentAlignment = Alignment.Center) {
                Canvas(Modifier.fillMaxSize().graphicsLayer { scaleX = pulseScale; scaleY = pulseScale }) {
                    drawCircle(scheme.outlineVariant.copy(alpha = 0.55f), size.minDimension / 2f, style = Stroke(1.dp.toPx()))
                    drawCircle(scheme.outlineVariant.copy(alpha = 0.30f), size.minDimension / 2.45f, style = Stroke(0.75.dp.toPx()))
                }
                NytheBrandEmblem(size = 86.dp)
            }
            Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(4.dp)) {
                Text("Nythe Vault Locked", style = MaterialTheme.typography.titleLarge, color = scheme.onSurface)
                Text("Hardware-backed encrypted session", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
            }
            NythePrimaryButton("Unlock with Biometrics", onUnlock, icon = NytheIcons.Lock)
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun NytheAppScreen(
    vm: NytheViewModel,
    biometricEnabled: Boolean = false,
    onToggleBiometric: (Boolean) -> Unit = {},
    onReplaySplash: () -> Unit = {},
    requestedAliasId: String? = null,
    onAliasOpened: () -> Unit = {},
    requestedTrackersUrl: String? = null,
    onTrackersUrlConsumed: () -> Unit = {},
    requestedQuickCreate: Boolean = false,
    onQuickCreateConsumed: () -> Unit = {}
) {
    val context = LocalContext.current
    val reducedMotion = LocalReducedMotion.current
    var showBackupDialog by remember { mutableStateOf(false) }
    var quickNoteAliasName by remember { mutableStateOf<String?>(null) }
    val durablePrefs by vm.prefs.dataFlow.collectAsStateWithLifecycle(initialValue = null)
    val aliasSearchEnabled = durablePrefs?.optBoolean("alias_search_enabled", false) ?: false
    val localScope = rememberCoroutineScope()

    val snap by vm.snapshot.collectAsStateWithLifecycle()
    val currentTab by vm.selectedTab.collectAsStateWithLifecycle()
    val canGoBack by vm.canGoBack.collectAsStateWithLifecycle()
    val authState by vm.authState.collectAsStateWithLifecycle()
    val isLoading by vm.isLoading.collectAsStateWithLifecycle()
    val isQuickCreating by vm.isQuickCreating.collectAsStateWithLifecycle()
    val activeSheet by vm.activeSheet.collectAsStateWithLifecycle()
    val currentActiveSheet by rememberUpdatedState(activeSheet)

    val isWebSession = snap.shell.capability == SessionCapability.FULL_WEB
    val aliases = snap.aliases
    val defaults = snap.defaults
    val dnsChecks = remember(snap.dnsChecks) { snap.dnsChecks.associate { it.domainId to it.checks } }
    val snackbarHostState = remember { SnackbarHostState() }

    val handleQuickCreated: (String) -> Unit = { created ->
        copyToClipboard(context, "Nythe Alias", created, showToast = false)
        localScope.launch {
            snackbarHostState.currentSnackbarData?.dismiss()
            if (snackbarHostState.showSnackbar("Copied: $created", "Add Note", duration = SnackbarDuration.Long) == SnackbarResult.ActionPerformed) {
                quickNoteAliasName = created
            }
        }
    }

    LaunchedEffect(requestedAliasId, authState.isLoggedIn, aliases) {
        if (!requestedAliasId.isNullOrBlank() && authState.isLoggedIn && aliases.any { it.id == requestedAliasId }) {
            vm.selectTab(MainNavTab.ALIASES); vm.openSheet(ActiveSheet.ManageAlias(requestedAliasId)); onAliasOpened()
        }
    }
    LaunchedEffect(requestedTrackersUrl, authState.isLoggedIn) {
        if (!requestedTrackersUrl.isNullOrBlank() && authState.isLoggedIn) { vm.openTrackersReportDeepLink(requestedTrackersUrl); onTrackersUrlConsumed() }
    }
    LaunchedEffect(requestedQuickCreate, authState.isLoggedIn) {
        if (requestedQuickCreate && authState.isLoggedIn) { onQuickCreateConsumed(); vm.createQuickAlias(onCreated = handleQuickCreated) }
    }
    BackHandler(enabled = canGoBack) { vm.navigateBack() }
    LaunchedEffect(aliases, authState.isLoggedIn) { if (authState.isLoggedIn) withContext(Dispatchers.IO) { NytheWidgetUpdater.updateAll(context) } }
    LaunchedEffect(Unit) {
        vm.toastEvents.collect { msg ->
            if (currentActiveSheet !is ActiveSheet.None) {
                Toast.makeText(context, msg, Toast.LENGTH_SHORT).show()
            } else {
                snackbarHostState.currentSnackbarData?.dismiss()
                snackbarHostState.showSnackbar(msg, duration = SnackbarDuration.Short)
            }
        }
    }
    LaunchedEffect(authState.isLoggedIn) {
        if (!authState.isLoggedIn) {
            AliasSearchIndex.clear(context)
            AliasWatchWorker.schedule(context, false)
            dev.nythe.app.widget.QuickAliasWidgetProvider.clearWidgetState(context)
            withContext(Dispatchers.IO) { NytheWidgetUpdater.updateAll(context) }
        }
    }

    if (!authState.isLoggedIn) {
        Scaffold(snackbarHost = { SnackbarHost(snackbarHostState) }) { setupPadding ->
            Box(Modifier.fillMaxSize().padding(setupPadding)) {
                SetupScreen(
                    authState, vm::updateBaseUrl, vm::updateUseCustomServer, vm::updateLoginMode,
                    vm::updateEmailInput, vm::updatePasswordInput, vm::updateOtpInput, vm::dismissTotpDialog,
                    vm::updateAccessKeyInput, vm::connectWithCredentials, vm::connectWithPasskey,
                    vm::connectWithAccessKey, vm::initiatePasswordReset, vm::confirmPasswordReset
                )
            }
        }
        return
    }

    val aliasLookup = remember(aliases) { aliases.associateBy { it.id } }
    val aliasRowsById = remember(snap.aliasPage) { snap.aliasPage.rows.associateBy { it.id } }
    val displayedAliases = remember(snap.aliasPage, aliasLookup) { snap.aliasPage.rows.mapNotNull { aliasLookup[it.id] } }
    val userInitials = remember(snap.userAccount.email, defaults.defaultRecipient, defaults.defaultDomain) {
        uniffiDeriveUserInitials(snap.userAccount.email, defaults.defaultRecipient, defaults.defaultDomain)
    }
    val activeStandardAliases = remember(aliases) { uniffiActiveStandardAliasNames(aliases) }
    val openCopyOrWildcard: (UiAlias) -> Unit = { alias ->
        if (alias.wildcard) vm.openSheet(ActiveSheet.WildcardGen(alias)) else copyToClipboard(context, "Nythe Alias", alias.name)
    }
    val aliasesListState = androidx.compose.foundation.lazy.rememberLazyListState()

    var aliasesSearchExpanded by rememberSaveable { mutableStateOf(false) }
    var showQuickDomainPicker by remember { mutableStateOf(false) }

    Scaffold(
        containerColor = MaterialTheme.colorScheme.background,
        topBar = {
            NytheCompactTopBar(
                title = currentTab.label,
                defaultDomain = defaults.defaultDomain,
                userInitials = userInitials,
                isWebSession = isWebSession,
                showSearchButton = currentTab == MainNavTab.ALIASES,
                searchActive = aliasesSearchExpanded || snap.filter.searchQuery.isNotEmpty(),
                onToggleSearch = {
                    if (aliasesSearchExpanded || snap.filter.searchQuery.isNotEmpty()) {
                        vm.updateSearchQuery("")
                        aliasesSearchExpanded = false
                    } else {
                        aliasesSearchExpanded = true
                    }
                },
                onDomainClick = if (isWebSession && defaults.availableDomains.isNotEmpty()) ({ showQuickDomainPicker = true }) else null,
                onProfileClick = { vm.openSheet(ActiveSheet.ProfileMenu) }
            )
        },
        snackbarHost = {
            SnackbarHost(snackbarHostState) { data ->
                Snackbar(data, shape = RoundedCornerShape(12.dp), containerColor = MaterialTheme.colorScheme.inverseSurface, contentColor = MaterialTheme.colorScheme.inverseOnSurface, actionColor = MaterialTheme.colorScheme.inversePrimary)
            }
        },
        bottomBar = {
            NytheFloatingDockBottomBar(
                currentTab = currentTab,
                isWebSession = isWebSession,
                canCreateAlias = snap.overview.canCreateAlias,
                isQuickCreating = isQuickCreating,
                onSelectTab = vm::selectTab,
                onCreateAlias = { vm.openSheet(ActiveSheet.CreateAlias) },
                onQuickCreateAlias = { vm.createQuickAlias(onCreated = handleQuickCreated) }
            )
        }
    ) { innerPadding ->
        Column(Modifier.fillMaxSize().padding(innerPadding)) {
            AnimatedContent(currentTab, transitionSpec = { if (reducedMotion) EnterTransition.None togetherWith ExitTransition.None else fadeIn(tween(150)).togetherWith(fadeOut(tween(110))) }, label = "main_tab") { tab ->
                when (tab) {
                    MainNavTab.HOME -> HomeDashboardTab(
                        snap.overview, snap.securityPosture, snap.recipients.size, snap.customDomains.size, snap.rules.size, snap.blocklist.size,
                        isLoading, defaults.defaultDomain, defaults.defaultFormat,
                        { vm.refreshAllData(true) },
                        vm::navigateToFilteredAliases, vm::selectTab,
                        { vm.openSheet(ActiveSheet.TrackersReportSheet()) },
                        { vm.openSheet(ActiveSheet.ReverseSend(activeStandardAliases.firstOrNull().orEmpty())) },
                        { vm.openSheet(ActiveSheet.AccountSheet) },
                        { vm.openSheet(ActiveSheet.ConfirmLogout) }
                    )
                    MainNavTab.ALIASES -> AliasesTab(
                        displayedAliases, aliases, aliasRowsById, isLoading, isWebSession, snap.filter,
                        aliasesSearchExpanded, { aliasesSearchExpanded = it }, aliasesListState,
                        { vm.refreshAliases(true) }, vm::updateSearchQuery, vm::selectFilterChip,
                        { vm.openSheet(ActiveSheet.FilterOptions) }, { vm.openSheet(ActiveSheet.ManageAlias(it.id)) },
                        openCopyOrWildcard, vm::toggleAliasEnabled, vm::toggleAliasPinned,
                        vm::bulkSetAliasesEnabled, vm::bulkSetAliasesPinned, vm::bulkDeleteAliases,
                        vm::bulkRestoreAliases, vm::bulkForgetAliases, { vm.openSheet(ActiveSheet.CreateAlias) }
                    )
                    MainNavTab.RECIPIENTS -> RecipientsTab(
                        aliases, snap.recipients, snap.customDomains, snap.dnsConfig, dnsChecks, defaults, isWebSession,
                        { vm.openSheet(ActiveSheet.ConfirmLogout) }, { email -> vm.addRecipient(email) }, vm::sendRecipientOtp, { id, otp -> vm.verifyRecipientOtp(id, otp) },
                        vm::updateRecipientPgp, vm::deleteRecipient, vm::addCustomDomain, vm::verifyDomainDns,
                        vm::updateCustomDomain, vm::deleteCustomDomain, vm::updateDefaultRecipient, vm::updateDefaultDomain,
                        { vm.syncServerDefaults(false) }
                    )
                    MainNavTab.RULES -> RulesAndBlocklistTab(
                        snap.rules, snap.blocklist, snap.recipients, defaults.availableRecipients, isWebSession,
                        { vm.openSheet(ActiveSheet.ConfirmLogout) }, vm::saveRule, vm::toggleRuleActive, vm::moveRuleOrder,
                        vm::deleteRule, vm::addBlocklistItem, vm::deleteBlocklistItem
                    )
                    MainNavTab.SETTINGS -> SettingsTab(
                        baseUrl = authState.baseUrl,
                        isWebSession = isWebSession,
                        defaultsState = defaults,
                        recipients = snap.recipients,
                        themeState = snap.theme,
                        onUpdateDefaultDomain = vm::updateDefaultDomain,
                        onUpdateDefaultRecipient = vm::updateDefaultRecipient,
                        onRefreshRecipients = vm::fetchRecipients,
                        onAddRecipient = vm::addRecipient,
                        onSendRecipientOtp = vm::sendRecipientOtp,
                        onVerifyRecipientOtp = vm::verifyRecipientOtp,
                        onUpdateDefaultFormat = vm::updateDefaultFormat,
                        onUpdateDefaultFromName = vm::updateDefaultFromName,
                        onUpdateIncludeRelayHeader = vm::updateIncludeRelayHeader,
                        onUpdateBlockTrackers = vm::updateBlockTrackers,
                        onUpdateUnsubscribeBehaviour = vm::updateUnsubscribeBehaviour,
                        onUpdateLogIssues = vm::updateLogIssues,
                        onUpdateDarkModeMode = vm::updateDarkModeMode,
                        onToggleDynamicColor = vm::toggleDynamicColor,
                        onToggleAmoledDark = vm::toggleAmoledDark,
                        onUpdateAccentPalette = vm::updateAccentPalette,
                        onUpdateAliasNoteColor = vm::updateAliasNoteColor,
                        onUpdateAppIcon = { icon ->
                            vm.updateAppIcon(icon)
                            localScope.launch {
                                if (withContext(Dispatchers.IO) { NytheLauncherIconManager.applyAppIcon(context, icon) }) {
                                    snackbarHostState.currentSnackbarData?.dismiss()
                                    snackbarHostState.showSnackbar("App icon switched to ${icon.label}")
                                }
                            }
                        },
                        onReplaySplash = onReplaySplash,
                        onToggleExpressiveMotion = vm::toggleExpressiveMotion,
                        onToggleReducedMotion = vm::toggleReducedMotion,
                        onSyncDefaults = { vm.syncServerDefaults(false) },
                        onOpenDiagnosticsSheet = { vm.openSheet(ActiveSheet.DiagnosticsSheet) },
                        onOpenAccountSheet = { vm.openSheet(ActiveSheet.AccountSheet) },
                        onOpenAnnouncementsSheet = { vm.openSheet(ActiveSheet.AnnouncementsSheet) },
                        biometricEnabled = biometricEnabled,
                        onToggleBiometric = onToggleBiometric,
                        blockScreenshotsEnabled = snap.blockScreenshotsEnabled,
                        onToggleBlockScreenshots = vm::updateBlockScreenshots,
                        aliasSearchEnabled = aliasSearchEnabled,
                        onToggleAliasSearch = { en -> localScope.launch { runCatching { vm.prefs.writeValuesAndPersist(mapOf("alias_search_enabled" to en)) }; if (!en) AliasSearchIndex.clear(context) } },
                        onOpenBackupDialog = { showBackupDialog = true },
                        onRequestLogout = { vm.openSheet(ActiveSheet.ConfirmLogout) }
                    )
                }
            }
        }
    }

    if (showBackupDialog) SecurityBackupDialog(onDismiss = { showBackupDialog = false }, onRestored = vm::rehydrateAfterRestore)
    quickNoteAliasName?.let { aliasName ->
        val target = aliases.firstOrNull { it.name == aliasName }
        var noteText by remember(aliasName) { mutableStateOf(target?.description.orEmpty()) }
        NytheModernDialog("Add Alias Note", aliasName, NytheIcons.Notes, LocalAliasNoteColor.current, "Save", onConfirm = {
            val cleaned = noteText.trim()
            if (target != null && cleaned.isNotEmpty()) vm.updateAliasMetadata(target, cleaned, target.fromName, target.recipients)
            quickNoteAliasName = null
        }, onDismiss = { quickNoteAliasName = null }) {
            NytheInputField(noteText, { noteText = it }, label = "Service or note")
            NytheQuickNotePresetsRow(noteText, { noteText = it })
        }
    }
    LaunchedEffect(aliases, aliasSearchEnabled, authState.isLoggedIn) {
        if (aliasSearchEnabled && authState.isLoggedIn && aliases.isNotEmpty()) AliasSearchIndex.replace(context, aliases)
    }

    if (showQuickDomainPicker) {
        val domainOptions = defaults.availableDomains.map { dom ->
            val cnt = aliases.count { it.deletedAt.isBlank() && it.domainPart.equals(dom, ignoreCase = true) }
            dom to if (cnt == 1) "@$dom · 1 alias" else "@$dom · $cnt aliases"
        }
        NytheOptionPickerDialog(
            title = "Default Domain",
            subtitle = "Choose the default domain for newly created aliases.",
            options = domainOptions,
            selectedKey = defaults.defaultDomain,
            onSelect = { vm.updateDefaultDomain(it); showQuickDomainPicker = false },
            onDismiss = { showQuickDomainPicker = false }
        )
    }
    when (val sheet = activeSheet) {
        ActiveSheet.None -> Unit
        ActiveSheet.ProfileMenu -> NytheCommandBottomSheet(
            authState.baseUrl, isWebSession, defaults, snap.userAccount, aliases.size, userInitials, vm::closeSheet,
            { vm.openSheet(ActiveSheet.DiagnosticsSheet) }, { vm.openSheet(ActiveSheet.AccountSheet) }, { vm.openSheet(ActiveSheet.AnnouncementsSheet) },
            { vm.openSheet(ActiveSheet.TrackersReportSheet()) }, { vm.openSheet(ActiveSheet.ReverseSend(activeStandardAliases.firstOrNull().orEmpty())) }, { vm.openSheet(ActiveSheet.ConfirmLogout) }
        )
        ActiveSheet.AccountSheet -> AccountBottomSheet(
            snap.userAccount, snap.accessKeys, snap.passkeys, aliases.size, vm::closeSheet,
            vm::sendAccountVerificationOtp, vm::verifyAccountEmailOtp, vm::changeAccountPassword, vm::changeAccountEmail,
            vm::initiateTotpSetup, vm::confirmTotpSetup, vm::disableTotp, vm::registerPasskeyCredential, vm::deletePasskeyCredential,
            vm::createAccessKey, vm::clearNewlyCreatedAccessKeyToken, vm::deleteAccessKey, vm::exportAliasesCsv, vm::importAliasesFromCsvText,
            vm::requestAccountDeletion, vm::confirmAccountDeletion
        )
        is ActiveSheet.StepUpAuth -> StepUpAuthBottomSheet(
            sheet.action, snap.userAccount.hasPassword, snap.passkeys.isNotEmpty() || !snap.userAccount.hasPassword,
            { vm.performStepUpWithPassword(it, sheet.action) }, { vm.performStepUpWithPasskey(it, sheet.action) }, vm::closeSheet
        )
        ActiveSheet.DiagnosticsSheet -> DiagnosticsBottomSheet(
            snap.diagnosticLogs, defaults.logIssues, snap.serverHealthStatus, vm::checkServerHealth,
            vm::updateLogIssues, vm::fetchBounceLogFile, vm::deleteAllDiagnosticLogs, vm::fetchDiagnosticLogs, vm::closeSheet
        )
        ActiveSheet.AnnouncementsSheet -> AnnouncementsBottomSheet(snap.announcements, vm::closeSheet)
        is ActiveSheet.TrackersReportSheet -> TrackersReportBottomSheet(sheet.initialUrl, vm::closeSheet)
        ActiveSheet.CreateAlias -> AddAliasBottomSheet(defaults, snap.customDomains, snap.wildcardInfo, vm::fetchWildcardDomainInfo, vm::closeSheet) { reqJson, onFinished ->
            vm.createAlias(reqJson, onFinished = onFinished) { copyToClipboard(context, "Nythe Alias", it, "Alias created and copied: $it") }
        }
        ActiveSheet.FilterOptions -> FilterOptionsBottomSheet(snap.filter, vm::applyFilterOptions, vm::resetFilterOptions, vm::closeSheet)
        is ActiveSheet.ManageAlias -> aliases.find { it.id == sheet.aliasId }?.let { target ->
            val watchManager = remember(context) { AliasWatchManager(context) }
            var isWatched by remember(target.id) { mutableStateOf(false) }
            LaunchedEffect(target.id) { isWatched = watchManager.isWatched(target.id) }
            ManageAliasBottomSheet(
                target, isWebSession, defaults.availableRecipients, vm::closeSheet,
                { vm.toggleAliasEnabled(target, it) }, { vm.toggleAliasPinned(target, it) }, isWatched,
                { en -> watchManager.setWatched(target.id, en).also { ok -> if (ok) isWatched = en else if (en) Toast.makeText(context, "Maximum 25 watched aliases", Toast.LENGTH_LONG).show() } },
                { d, f, r -> vm.updateAliasMetadata(target, d, f, r) }, { v, u -> vm.pauseAlias(target.id, v, u) }, { vm.unpauseAlias(target.id) },
                { vm.restoreAlias(target) }, { vm.forgetAlias(target) }, { vm.openSheet(ActiveSheet.ReverseSend(target.name)) },
                { vm.openSheet(ActiveSheet.WildcardGen(target)) }, { vm.openSheet(ActiveSheet.ConfirmDelete(target)) }
            )
        }
        is ActiveSheet.WildcardGen -> WildcardGeneratorBottomSheet(sheet.alias, vm::closeSheet)
        is ActiveSheet.ReverseSend -> ReverseAliasSendBottomSheet(sheet.initialAlias, activeStandardAliases, vm::closeSheet)
        is ActiveSheet.ConfirmDelete -> NytheModernDialog("Delete Alias", "Move ${sheet.alias.name} to Trash? Incoming emails will be rejected and the alias can be restored within 90 days.", NytheIcons.Trash2, MaterialTheme.colorScheme.error, "Delete", isDestructive = true, onConfirm = { vm.deleteAliasConfirmed(sheet.alias) }, onDismiss = vm::closeSheet) {}
        ActiveSheet.ConfirmLogout -> NytheModernDialog(
            "Sign Out & Clear Cache",
            "Only local device data will be wiped:",
            NytheIcons.LogOut,
            MaterialTheme.colorScheme.error,
            "Sign Out",
            isDestructive = true,
            onConfirm = vm::logoutConfirmed,
            onDismiss = vm::closeSheet
        ) {
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("Session tokens", "Offline alias cache").forEach { item ->
                    Surface(
                        shape = RoundedCornerShape(10.dp),
                        color = MaterialTheme.colorScheme.errorContainer.copy(alpha = 0.45f),
                        border = androidx.compose.foundation.BorderStroke(0.75.dp, MaterialTheme.colorScheme.error.copy(alpha = 0.4f)),
                        modifier = Modifier.weight(1f)
                    ) {
                        Text(item, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = MaterialTheme.colorScheme.onErrorContainer, textAlign = TextAlign.Center, modifier = Modifier.padding(horizontal = 8.dp, vertical = 8.dp))
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
private fun NytheFloatingDockBottomBar(
    currentTab: MainNavTab,
    isWebSession: Boolean,
    canCreateAlias: Boolean,
    isQuickCreating: Boolean,
    onSelectTab: (MainNavTab) -> Unit,
    onCreateAlias: () -> Unit,
    onQuickCreateAlias: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val reducedMotion = LocalReducedMotion.current
    val haptic = LocalHapticFeedback.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .windowInsetsPadding(WindowInsets.navigationBars)
            .padding(horizontal = 14.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp)
    ) {
        Surface(
            modifier = Modifier.weight(1f).height(52.dp),
            shape = CircleShape,
            color = scheme.surfaceContainerLow,
            border = androidx.compose.foundation.BorderStroke(1.dp, scheme.outlineVariant.copy(alpha = 0.6f)),
            shadowElevation = 6.dp,
            tonalElevation = 0.dp
        ) {
            Row(
                Modifier.fillMaxSize().padding(horizontal = 5.dp, vertical = 5.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                MainNavTab.entries.forEach { tab ->
                    val selected = currentTab == tab
                    val locked = !isWebSession && (tab == MainNavTab.RECIPIENTS || tab == MainNavTab.RULES)
                    val anim = if (reducedMotion) snap<Color>() else tween(140)
                    val tint by animateColorAsState(
                        when {
                            selected -> scheme.primary
                            locked -> scheme.outline
                            else -> scheme.onSurfaceVariant
                        },
                        anim,
                        label = "nt_${tab.name}"
                    )
                    val pillBg by animateColorAsState(
                        if (selected) scheme.primary.copy(alpha = 0.15f) else Color.Transparent,
                        anim,
                        label = "np_${tab.name}"
                    )
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .clip(CircleShape)
                            .background(pillBg)
                            .clickable(remember { MutableInteractionSource() }, null) { onSelectTab(tab) },
                        contentAlignment = Alignment.Center
                    ) {
                        Box(contentAlignment = Alignment.TopEnd) {
                            Icon(if (selected) tab.selectedIcon else tab.icon, tab.label, tint = tint, modifier = Modifier.size(20.dp))
                            if (locked) Icon(NytheIcons.Lock, "Requires Web Session", tint = scheme.outline, modifier = Modifier.offset(6.dp, (-3).dp).size(10.dp))
                        }
                    }
                }
            }
        }
        if (canCreateAlias) {
            val fabShape = RoundedCornerShape(17.dp)
            Box(
                modifier = Modifier
                    .size(52.dp)
                    .clip(fabShape)
                    .background(
                        Brush.linearGradient(
                            listOf(scheme.primary.copy(alpha = 0.22f), scheme.surfaceContainerHigh)
                        )
                    )
                    .border(1.25.dp, scheme.primary.copy(alpha = 0.68f), fabShape)
                    .combinedClickable(
                        onClick = onCreateAlias,
                        onLongClick = {
                            if (!isQuickCreating) {
                                haptic.performHapticFeedback(HapticFeedbackType.LongPress)
                                onQuickCreateAlias()
                            }
                        }
                    ),
                contentAlignment = Alignment.Center
            ) {
                if (isQuickCreating) {
                    CircularProgressIndicator(Modifier.size(20.dp), strokeWidth = 2.dp, color = scheme.primary)
                } else {
                    Icon(NytheIcons.Add, "Create Alias (long press for Quick Alias)", tint = scheme.primary, modifier = Modifier.size(24.dp))
                }
            }
        }
    }
}

@Composable
private fun NytheCompactTopBar(
    title: String,
    defaultDomain: String,
    userInitials: String,
    isWebSession: Boolean,
    showSearchButton: Boolean = false,
    searchActive: Boolean = false,
    onToggleSearch: () -> Unit = {},
    onDomainClick: (() -> Unit)? = null,
    onProfileClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalNytheSemanticColors.current
    Surface(color = scheme.background, contentColor = scheme.onBackground, modifier = Modifier.fillMaxWidth()) {
        Row(
            Modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.statusBars).heightIn(min = 60.dp).padding(start = 16.dp, end = 12.dp, top = 6.dp, bottom = 4.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Column(Modifier.weight(1f), verticalArrangement = Arrangement.spacedBy(3.dp)) {
                Text(title, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                if (defaultDomain.isNotBlank()) {
                    val domainPillMod = if (onDomainClick != null) Modifier.clip(RoundedCornerShape(12.dp)).clickable(onClick = onDomainClick) else Modifier
                    Row(
                        modifier = domainPillMod.background(scheme.surfaceContainerLow, RoundedCornerShape(12.dp))
                            .border(0.75.dp, scheme.outlineVariant.copy(alpha = 0.55f), RoundedCornerShape(12.dp))
                            .padding(horizontal = 8.dp, vertical = 3.dp),
                        verticalAlignment = Alignment.CenterVertically,
                        horizontalArrangement = Arrangement.spacedBy(5.dp)
                    ) {
                        Box(Modifier.size(6.dp).clip(CircleShape).background(if (isWebSession) scheme.primary else semantic.paused))
                        Text(
                            if (isWebSession) "@$defaultDomain" else "@$defaultDomain · Lite",
                            fontSize = 11.5.sp,
                            fontFamily = FontFamily.Monospace,
                            color = scheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                        if (onDomainClick != null) {
                            Icon(NytheIcons.ChevronDown, "Switch default domain", tint = scheme.onSurfaceVariant, modifier = Modifier.size(13.dp))
                        }
                    }
                }
            }
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (showSearchButton) {
                    Box(
                        Modifier.size(40.dp).clip(RoundedCornerShape(13.dp))
                            .background(if (searchActive) scheme.primary.copy(alpha = 0.16f) else scheme.surfaceContainerLow)
                            .border(1.dp, if (searchActive) scheme.primary else scheme.outlineVariant.copy(alpha = 0.55f), RoundedCornerShape(13.dp))
                            .clickable(onClick = onToggleSearch),
                        contentAlignment = Alignment.Center
                    ) {
                        Icon(NytheIcons.Search, "Toggle search", tint = if (searchActive) scheme.primary else scheme.onSurface, modifier = Modifier.size(18.dp))
                    }
                }
                Box(Modifier.size(44.dp).clip(CircleShape).clickable(onClick = onProfileClick), contentAlignment = Alignment.Center) {
                    Box(Modifier.size(38.dp)) {
                        Box(
                            Modifier.fillMaxSize().clip(CircleShape)
                                .background(scheme.surfaceContainerHigh)
                                .border(1.25.dp, scheme.primary.copy(alpha = 0.55f), CircleShape),
                            contentAlignment = Alignment.Center
                        ) {
                            Text(userInitials, fontSize = 12.5.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
                        }

                    }
                }
            }
        }
    }
}

@Composable
private fun NytheCommandBottomSheet(
    baseUrl: String, isWebSession: Boolean, defaultsState: DefaultsUiState, userAccount: UiUserAccount, aliasCount: Int, userInitials: String,
    onDismiss: () -> Unit, onOpenDiagnostics: () -> Unit, onOpenAccount: () -> Unit, onOpenAnnouncements: () -> Unit,
    onOpenTrackersReport: () -> Unit, onOpenReverseSend: () -> Unit, onRequestLogout: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val hub = remember(baseUrl, isWebSession, defaultsState, userAccount, aliasCount) {
        uniffiPresentCommandHub(baseUrl, dev.nythe.app.BuildConfig.VERSION_NAME, isWebSession, defaultsState, userAccount, aliasCount.toUInt())
    }
    NytheSheetScaffold("Command Hub", hub.subtitle, onDismiss = onDismiss) {
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            NytheCard(radius = 16.dp) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    Box(Modifier.size(42.dp).clip(CircleShape).background(scheme.surfaceContainerHigh).border(0.75.dp, scheme.outlineVariant, CircleShape), contentAlignment = Alignment.Center) {
                        Text(userInitials, style = MaterialTheme.typography.titleSmall, color = scheme.onSurface)
                    }
                    Column(Modifier.weight(1f)) {
                        Text(hub.accountTitle, style = MaterialTheme.typography.titleSmall, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text(hub.accountSubtitle, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                }
            }
            NytheSettingsGroupCard {
                hub.rows.forEachIndexed { idx, row ->
                    if (idx > 0) NytheGroupDivider()
                    NytheSchemaRow(row) {
                        when (row.actionKey) {
                            "reverse_send" -> onOpenReverseSend()
                            "trackers" -> onOpenTrackersReport()
                            "diagnostics" -> onOpenDiagnostics()
                            "account" -> onOpenAccount()
                            "announcements" -> onOpenAnnouncements()
                            "logout" -> onRequestLogout()
                        }
                    }
                }
            }
            Text(hub.footerLine, style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
        }
    }
}
