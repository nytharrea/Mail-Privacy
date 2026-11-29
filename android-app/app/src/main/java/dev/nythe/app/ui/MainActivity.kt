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
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalContext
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
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import dev.nythe.app.core.NytheLauncherIconManager
import dev.nythe.app.core.SecurePrefsManager
import dev.nythe.app.core.uniffi.SessionCapability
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
import dev.nythe.app.ui.viewmodel.toTab
import dev.nythe.app.widget.NytheWidgetUpdater

class MainActivity : FragmentActivity() {
    companion object {
        const val EXTRA_QUICK_CREATE_ALIAS = "dev.nythe.app.EXTRA_QUICK_CREATE_ALIAS"
    }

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
        intent.getStringExtra(AliasWatchWorker.EXTRA_WATCHED_ALIAS_ID)?.takeIf { it.isNotBlank() }?.let { pendingAliasId = it }
        if (intent.getBooleanExtra(EXTRA_QUICK_CREATE_ALIAS, false) || intent.action == "dev.nythe.app.action.QUICK_CREATE_ALIAS") {
            pendingQuickCreate = true
        }
        when (intent.action) {
            Intent.ACTION_VIEW -> intent.data?.toString()?.takeIf { it.contains("trackers-report", true) }?.let { pendingTrackersUrl = it }
            Intent.ACTION_SEND -> intent.getStringExtra(Intent.EXTRA_TEXT)?.trim()?.takeIf { it.contains("trackers-report#", true) }?.let { pendingTrackersUrl = it }
        }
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

    private fun changeBiometric(enabled: Boolean) {
        authenticate {
            lifecycleScope.launch {
                runCatching { securePrefs.writeValuesAndPersist(mapOf("biometric_enabled" to enabled)) }
                    .onSuccess { biometricEnabled = enabled; appLocked = false }
                    .onFailure { Toast.makeText(this@MainActivity, "Could not save app lock preference", Toast.LENGTH_LONG).show() }
            }
        }
    }

    override fun onStop() {
        super.onStop()
        if (biometricEnabled && sessionConfigured && !externalDocumentFlow) appLocked = true
    }

    override fun onResume() {
        super.onResume()
        if (splashDone && appLocked && !promptShowing) window.decorView.post { if (appLocked) authenticate() }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleIncomingIntent(intent)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        if (Build.VERSION.SDK_INT >= 33) setRecentsScreenshotEnabled(false)
        handleIncomingIntent(intent)
        val prefs = SecurePrefsManager(this)
        securePrefs = prefs
        lifecycleScope.launch {
            prefs.dataFlow.collect { stored ->
                val bio = stored.optBoolean("biometric_enabled", false)
                val configured = stored.optString("bearer_token", "").trim().isNotEmpty()
                biometricEnabled = bio; sessionConfigured = configured
                if (!initialPrefsLoaded) {
                    initialPrefsLoaded = true; appLocked = bio && configured
                } else if (!configured) appLocked = false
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
            val storeHydrated = snap.revision > 0uL
            val useDark = when (theme.darkModeMode) { 1 -> true; 0 -> false; else -> isSystemInDarkTheme() }

            LaunchedEffect(storeHydrated, activeIcon) {
                if (storeHydrated) {
                    withContext(Dispatchers.IO) {
                        NytheLauncherIconManager.applyAppIcon(this@MainActivity, activeIcon)
                    }
                }
            }

            LaunchedEffect(splashDone, appLocked, sessionConfigured) {
                if (splashDone && appLocked && sessionConfigured && !promptShowing) {
                    window.decorView.post { if (appLocked && !promptShowing) authenticate() }
                }
            }

            NytheTheme(
                darkTheme = useDark,
                dynamicColor = theme.dynamicColorEnabled,
                amoledDark = theme.amoledDarkEnabled,
                accentPalette = theme.accentPalette,
                aliasNoteColor = theme.aliasNoteColor,
                appIcon = activeIcon,
                expressiveMotion = theme.expressiveMotionEnabled,
                reducedMotion = theme.reducedMotionEnabled
            ) {
                Surface(Modifier.fillMaxSize(), color = MaterialTheme.colorScheme.background) {
                    Box(Modifier.fillMaxSize()) {
                        if (initialPrefsLoaded) {
                            if (appLocked && sessionConfigured) {
                                VaultLockScreen(onUnlock = ::authenticate)
                            } else {
                                NytheAppScreen(
                                    vm = vm,
                                    biometricEnabled = biometricEnabled,
                                    onToggleBiometric = ::changeBiometric,
                                    onReplaySplash = {
                                        splashReplayToken += 1
                                        splashDone = false
                                    },
                                    requestedAliasId = pendingAliasId,
                                    onAliasOpened = { pendingAliasId = null },
                                    requestedTrackersUrl = pendingTrackersUrl,
                                    onTrackersUrlConsumed = { pendingTrackersUrl = null },
                                    requestedQuickCreate = pendingQuickCreate,
                                    onQuickCreateConsumed = { pendingQuickCreate = false }
                                )
                            }
                        }

                        AnimatedVisibility(
                            visible = !initialPrefsLoaded || !splashDone,
                            enter = fadeIn(tween(120)),
                            exit = fadeOut(tween(if (theme.reducedMotionEnabled) 0 else 220))
                        ) {
                            NytheLaunchScreen(
                                appIcon = activeIcon,
                                reducedMotion = theme.reducedMotionEnabled,
                                replayToken = splashReplayToken,
                                readyToExit = initialPrefsLoaded,
                                onFinished = { splashDone = true }
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun NytheLaunchScreen(
    appIcon: NytheAppIcon,
    reducedMotion: Boolean,
    replayToken: Int,
    readyToExit: Boolean,
    onFinished: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val emphasizedDecel = remember { CubicBezierEasing(0.05f, 0.7f, 0.1f, 1.0f) }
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
            entryAnim.snapTo(1f)
            slashAnim.snapTo(1f)
            accentAnim.snapTo(1f)
            pulseAnim.snapTo(1f)
            wordmarkAnim.snapTo(1f)
            delay(160)
        } else {
            if (isReplay) {
                // Settings Preview replay: full 3-phase entrance from pure envelope
                entryAnim.animateTo(1f, tween(340, easing = emphasizedDecel))
                delay(40)
            } else {
                // Cold start: exact 116dp Phase-1 pure envelope is already visible from system splash
                delay(90)
            }
            // Phase 2: Diagonal red slash sweeps top-right -> bottom-left,
            // igniting the upper-left corner & inward '>' chevron + micro Material spring settle
            launch {
                delay(70)
                accentAnim.animateTo(1f, tween(250, easing = emphasizedDecel))
            }
            launch {
                delay(230)
                pulseAnim.animateTo(1.038f, tween(120, easing = FastOutSlowInEasing))
                pulseAnim.animateTo(1f, tween(160, easing = emphasizedDecel))
            }
            slashAnim.animateTo(1f, tween(370, easing = emphasizedDecel))
            // Phase 3: Nythe wordmark & privacy subtitle glide cleanly below the centered mark
            wordmarkAnim.animateTo(1f, tween(280, easing = emphasizedDecel))
            delay(150)
        }
        animFinished = true
    }

    LaunchedEffect(animFinished, readyToExit) {
        if (animFinished && readyToExit) {
            currentOnFinished()
        }
    }

    val iconScale = (0.84f + 0.16f * entryAnim.value) * pulseAnim.value

    // Full edge-to-edge centering (no safeDrawing inset shift) so the 116dp mark matches
    // Android 12+ SplashScreenView's exact screen center pixel-for-pixel.
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(scheme.background)
            .then(
                if (isReplay) {
                    Modifier.clickable(
                        interactionSource = remember { MutableInteractionSource() },
                        indication = null,
                        onClick = onFinished
                    )
                } else {
                    Modifier
                }
            ),
        contentAlignment = Alignment.Center
    ) {
        // Subtle Material 3 tonal ambient aura that glows as the slash locks into place
        Canvas(
            modifier = Modifier
                .size(224.dp)
                .graphicsLayer { alpha = accentAnim.value * 0.22f }
        ) {
            drawCircle(
                brush = androidx.compose.ui.graphics.Brush.radialGradient(
                    colors = listOf(appIcon.darkSlash, androidx.compose.ui.graphics.Color.Transparent)
                ),
                radius = size.minDimension / 2f
            )
        }

        NytheBrandEmblem(
            size = 116.dp,
            appIcon = appIcon,
            useDarkTile = true,
            slashProgress = slashAnim.value,
            accentProgress = accentAnim.value,
            modifier = Modifier.graphicsLayer {
                alpha = entryAnim.value
                scaleX = iconScale
                scaleY = iconScale
            }
        )

        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(4.dp),
            modifier = Modifier
                .align(Alignment.Center)
                .offset(y = 94.dp)
                .graphicsLayer {
                    alpha = wordmarkAnim.value
                    translationY = (1f - wordmarkAnim.value) * 12.dp.toPx()
                }
        ) {
            Text(
                "Nythe",
                style = MaterialTheme.typography.headlineSmall,
                fontWeight = FontWeight.SemiBold,
                letterSpacing = 0.4.sp,
                color = scheme.onSurface
            )
            Text(
                "Your inbox. Your privacy.",
                style = MaterialTheme.typography.bodySmall,
                color = scheme.onSurfaceVariant
            )
        }
    }
}

@Composable
private fun VaultLockScreen(onUnlock: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    val reducedMotion = LocalReducedMotion.current
    val pulseScale = if (reducedMotion) 1f else rememberInfiniteTransition(label = "vault").animateFloat(0.96f, 1.05f, infiniteRepeatable(tween(1800), RepeatMode.Reverse), label = "vault_s").value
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
    val toastMessage by vm.toastMessage.collectAsStateWithLifecycle()

    val isWebSession = snap.shell.capability == SessionCapability.FULL_WEB
    val aliases = snap.aliases
    val defaults = snap.defaults
    val dnsChecks = remember(snap.dnsChecks) { snap.dnsChecks.associate { it.domainId to it.checks } }
    val snackbarHostState = remember { SnackbarHostState() }

    val handleQuickCreated: (String) -> Unit = { created ->
        copyToClipboard(context, "Nythe Alias", created, showToast = false)
        localScope.launch {
            snackbarHostState.currentSnackbarData?.dismiss()
            val result = snackbarHostState.showSnackbar(
                message = "Copied: $created",
                actionLabel = "Add Note",
                duration = SnackbarDuration.Long
            )
            if (result == SnackbarResult.ActionPerformed) {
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
        if (requestedQuickCreate && authState.isLoggedIn) {
            onQuickCreateConsumed()
            vm.createQuickAlias(onCreated = handleQuickCreated)
        }
    }
    BackHandler(enabled = canGoBack) { vm.navigateBack() }
    LaunchedEffect(aliases, authState.isLoggedIn) {
        if (authState.isLoggedIn) withContext(Dispatchers.IO) { NytheWidgetUpdater.updateAll(context) }
    }
    LaunchedEffect(toastMessage) { toastMessage?.let { vm.clearToast(); snackbarHostState.showSnackbar(it, duration = SnackbarDuration.Short) } }
    LaunchedEffect(authState.isLoggedIn) { if (!authState.isLoggedIn) { AliasSearchIndex.clear(context); AliasWatchWorker.schedule(context, false) } }

    if (!authState.isLoggedIn) {
        SetupScreen(
            authState = authState,
            onBaseUrlChange = vm::updateBaseUrl,
            onUseCustomServerChange = vm::updateUseCustomServer,
            onLoginModeChange = vm::updateLoginMode,
            onEmailChange = vm::updateEmailInput, onPasswordChange = vm::updatePasswordInput, onOtpChange = vm::updateOtpInput,
            onDismissTotp = vm::dismissTotpDialog, onAccessKeyChange = vm::updateAccessKeyInput,
            onConnectWithCredentials = vm::connectWithCredentials, onConnectWithPasskey = vm::connectWithPasskey,
            onConnectWithAccessKey = vm::connectWithAccessKey, onInitiatePasswordReset = vm::initiatePasswordReset,
            onConfirmPasswordReset = vm::confirmPasswordReset
        )
        return
    }

    val aliasLookup = remember(aliases) { aliases.associateBy { it.id } }
    val aliasRowsById = remember(snap.aliasPage) { snap.aliasPage.rows.associateBy { it.id } }
    val displayedAliases = remember(snap.aliasPage, aliasLookup) { snap.aliasPage.rows.mapNotNull { aliasLookup[it.id] } }
    val userInitials = remember(snap.userAccount.email, defaults.defaultRecipient, defaults.defaultDomain) {
        snap.userAccount.email.ifBlank { defaults.defaultRecipient.ifBlank { defaults.defaultDomain } }.take(2).uppercase()
    }
    val openCopyOrWildcard: (UiAlias) -> Unit = { alias ->
        if (alias.wildcard) vm.openSheet(ActiveSheet.WildcardGen(alias)) else copyToClipboard(context, "Nythe Alias", alias.name)
    }
    val firstActiveAlias = { aliases.firstOrNull { it.enabled && !it.wildcard && it.deletedAt.isBlank() }?.name.orEmpty() }

    Scaffold(
        containerColor = MaterialTheme.colorScheme.background,
        topBar = {
            NytheCompactTopBar(currentTab.label, defaults.defaultDomain, userInitials, isWebSession, { vm.openSheet(ActiveSheet.ProfileMenu) })
        },
        snackbarHost = {
            SnackbarHost(snackbarHostState) { data ->
                Snackbar(
                    snackbarData = data,
                    shape = RoundedCornerShape(12.dp),
                    containerColor = MaterialTheme.colorScheme.inverseSurface,
                    contentColor = MaterialTheme.colorScheme.inverseOnSurface,
                    actionColor = MaterialTheme.colorScheme.inversePrimary
                )
            }
        },
        bottomBar = { NytheFlushHairlineBottomBar(currentTab, isWebSession, vm::selectTab) },
        floatingActionButton = {
            if (currentTab == MainNavTab.ALIASES && snap.overview.canCreateAlias) {
                Surface(onClick = { vm.openSheet(ActiveSheet.CreateAlias) }, shape = RoundedCornerShape(15.dp), color = MaterialTheme.colorScheme.primary, contentColor = MaterialTheme.colorScheme.onPrimary, shadowElevation = 4.dp, modifier = Modifier.size(48.dp)) {
                    Box(contentAlignment = Alignment.Center) { Icon(NytheIcons.Add, "Create Alias", modifier = Modifier.size(22.dp)) }
                }
            }
        }
    ) { innerPadding ->
        Column(Modifier.fillMaxSize().padding(innerPadding)) {
            AnimatedContent(
                targetState = currentTab,
                transitionSpec = { if (reducedMotion) EnterTransition.None togetherWith ExitTransition.None else fadeIn(tween(150)).togetherWith(fadeOut(tween(110))) },
                label = "main_tab"
            ) { tab ->
                when (tab) {
                    MainNavTab.HOME -> HomeDashboardTab(
                        snapshot = snap.overview,
                        securityPosture = snap.securityPosture,
                        recipientsCount = snap.recipients.size,
                        customDomainsCount = snap.customDomains.size,
                        rulesCount = snap.rules.size,
                        blocklistCount = snap.blocklist.size,
                        isLoading = isLoading,
                        isQuickCreating = isQuickCreating,
                        defaultDomain = defaults.defaultDomain,
                        defaultFormat = defaults.defaultFormat,
                        onRefresh = { vm.refreshAllData(showIndicator = true) },
                        onQuickCreateAlias = { cb -> vm.createQuickAlias { handleQuickCreated(it); cb(it) } },
                        onNavigateToFilter = vm::navigateToFilteredAliases,
                        onNavigateToTab = vm::selectTab,
                        onOpenTrackersReport = { vm.openSheet(ActiveSheet.TrackersReportSheet()) },
                        onOpenReverseSend = { vm.openSheet(ActiveSheet.ReverseSend(firstActiveAlias())) },
                        onOpenAccountSheet = { vm.openSheet(ActiveSheet.AccountSheet) },
                        onOpenCreateAlias = { vm.openSheet(ActiveSheet.CreateAlias) },
                        onRequestSwitchToWebSession = { vm.openSheet(ActiveSheet.ConfirmLogout) }
                    )
                    MainNavTab.ALIASES -> AliasesTab(
                        aliases = displayedAliases, aliasRowsById = aliasRowsById, isLoading = isLoading, isWebSession = isWebSession, filterState = snap.filter,
                        onRefresh = { vm.refreshAliases(showIndicator = true) }, onSearchQueryChange = vm::updateSearchQuery, onSelectFilterChip = vm::selectFilterChip,
                        onOpenFilterSheet = { vm.openSheet(ActiveSheet.FilterOptions) }, onSelectAlias = { vm.openSheet(ActiveSheet.ManageAlias(it.id)) },
                        onCopyOrWildcard = openCopyOrWildcard, onToggleEnabled = vm::toggleAliasEnabled, onTogglePinned = vm::toggleAliasPinned,
                        onBulkSetEnabled = vm::bulkSetAliasesEnabled, onBulkSetPinned = vm::bulkSetAliasesPinned, onBulkDelete = vm::bulkDeleteAliases,
                        onBulkRestore = vm::bulkRestoreAliases, onBulkForget = vm::bulkForgetAliases, onOpenCreateSheet = { vm.openSheet(ActiveSheet.CreateAlias) }
                    )
                    MainNavTab.RECIPIENTS -> RecipientsTab(
                        aliases = aliases, recipients = snap.recipients, customDomains = snap.customDomains, dnsConfig = snap.dnsConfig, dnsCheckResults = dnsChecks,
                        defaultsState = defaults, isWebSession = isWebSession, onRequestSwitchToWebSession = { vm.openSheet(ActiveSheet.ConfirmLogout) },
                        onAddRecipient = vm::addRecipient, onSendRecipientOtp = vm::sendRecipientOtp, onVerifyRecipientOtp = vm::verifyRecipientOtp,
                        onUpdateRecipientPgp = vm::updateRecipientPgp, onDeleteRecipient = vm::deleteRecipient, onAddCustomDomain = vm::addCustomDomain,
                        onVerifyDomainDns = vm::verifyDomainDns, onUpdateCustomDomain = vm::updateCustomDomain, onDeleteCustomDomain = vm::deleteCustomDomain,
                        onUpdateDefaultRecipient = vm::updateDefaultRecipient, onUpdateDefaultDomain = vm::updateDefaultDomain,
                        onUpdateDefaultFormat = vm::updateDefaultFormat, onSyncDefaults = { vm.syncServerDefaults(silent = false) }
                    )
                    MainNavTab.RULES -> RulesAndBlocklistTab(
                        rules = snap.rules, blocklist = snap.blocklist, recipients = snap.recipients, availableRecipients = defaults.availableRecipients,
                        isWebSession = isWebSession, onRequestSwitchToWebSession = { vm.openSheet(ActiveSheet.ConfirmLogout) },
                        onSaveRule = vm::saveRule, onToggleRuleActive = vm::toggleRuleActive, onMoveRuleOrder = vm::moveRuleOrder, onDeleteRule = vm::deleteRule,
                        onAddBlocklistItem = vm::addBlocklistItem, onDeleteBlocklistItem = vm::deleteBlocklistItem, onRefresh = { vm.fetchRules(); vm.fetchBlocklist() }
                    )
                    MainNavTab.SETTINGS -> SettingsTab(
                        baseUrl = authState.baseUrl, isWebSession = isWebSession, defaultsState = defaults, themeState = snap.theme,
                        onUpdateDefaultDomain = vm::updateDefaultDomain, onUpdateDefaultRecipient = vm::updateDefaultRecipient, onUpdateDefaultFormat = vm::updateDefaultFormat,
                        onUpdateDefaultFromName = vm::updateDefaultFromName, onUpdateIncludeRelayHeader = vm::updateIncludeRelayHeader,
                        onUpdateBlockTrackers = vm::updateBlockTrackers, onUpdateUnsubscribeBehaviour = vm::updateUnsubscribeBehaviour,
                        onUpdateLogIssues = vm::updateLogIssues, onUpdateDarkModeMode = vm::updateDarkModeMode, onToggleDynamicColor = vm::toggleDynamicColor,
                        onToggleAmoledDark = vm::toggleAmoledDark, onUpdateAccentPalette = vm::updateAccentPalette, onUpdateAliasNoteColor = vm::updateAliasNoteColor,
                        onUpdateAppIcon = { icon ->
                            vm.updateAppIcon(icon)
                            localScope.launch {
                                val changed = withContext(Dispatchers.IO) { NytheLauncherIconManager.applyAppIcon(context, icon) }
                                if (changed) {
                                    snackbarHostState.currentSnackbarData?.dismiss()
                                    snackbarHostState.showSnackbar("App icon switched to ${icon.label}")
                                }
                            }
                        },
                        onReplaySplash = onReplaySplash,
                        onToggleExpressiveMotion = vm::toggleExpressiveMotion,
                        onToggleReducedMotion = vm::toggleReducedMotion, onSyncDefaults = { vm.syncServerDefaults(silent = false) },
                        onOpenDiagnosticsSheet = { vm.openSheet(ActiveSheet.DiagnosticsSheet) },
                        onOpenAccountSheet = { vm.openSheet(ActiveSheet.AccountSheet) }, onOpenAnnouncementsSheet = { vm.openSheet(ActiveSheet.AnnouncementsSheet) },
                        biometricEnabled = biometricEnabled, onToggleBiometric = onToggleBiometric, aliasSearchEnabled = aliasSearchEnabled,
                        onToggleAliasSearch = { enabled -> localScope.launch { runCatching { vm.prefs.writeValuesAndPersist(mapOf("alias_search_enabled" to enabled)) }; if (!enabled) AliasSearchIndex.clear(context) } },
                        onOpenBackupDialog = { showBackupDialog = true }, onRequestLogout = { vm.openSheet(ActiveSheet.ConfirmLogout) }
                    )
                }
            }
        }
    }

    if (showBackupDialog) SecurityBackupDialog(onDismiss = { showBackupDialog = false })
    quickNoteAliasName?.let { aliasName ->
        val target = aliases.firstOrNull { it.name == aliasName }
        var noteText by remember(aliasName) { mutableStateOf(target?.description.orEmpty()) }
        NytheModernDialog(
            title = "Add Alias Note",
            subtitle = aliasName,
            icon = NytheIcons.Notes,
            iconTint = LocalAliasNoteColor.current,
            confirmText = "Save",
            onConfirm = {
                val cleaned = noteText.trim()
                if (target != null && cleaned.isNotEmpty()) {
                    vm.updateAliasMetadata(target, cleaned, target.fromName, target.recipients)
                }
                quickNoteAliasName = null
            },
            onDismiss = { quickNoteAliasName = null }
        ) {
            NytheInputField(noteText, { noteText = it }, label = "Service or note")
            NytheQuickNotePresetsRow(selectedNote = noteText, onSelect = { noteText = it })
        }
    }
    LaunchedEffect(aliases, aliasSearchEnabled, authState.isLoggedIn) {
        if (aliasSearchEnabled && authState.isLoggedIn && aliases.isNotEmpty()) AliasSearchIndex.replace(context, aliases)
    }

    when (val sheet = activeSheet) {
        ActiveSheet.None -> Unit
        ActiveSheet.ProfileMenu -> NytheCommandBottomSheet(
            authState.baseUrl, isWebSession, defaults, snap.userAccount, aliases.size, userInitials, vm::closeSheet,
            { vm.openSheet(ActiveSheet.DiagnosticsSheet) }, { vm.openSheet(ActiveSheet.AccountSheet) }, { vm.openSheet(ActiveSheet.AnnouncementsSheet) },
            { vm.openSheet(ActiveSheet.TrackersReportSheet()) }, { vm.openSheet(ActiveSheet.ReverseSend(firstActiveAlias())) }, { vm.openSheet(ActiveSheet.ConfirmLogout) }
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
        ActiveSheet.CreateAlias -> AddAliasBottomSheet(defaults, snap.customDomains, snap.wildcardInfo, vm::fetchWildcardDomainInfo, vm::closeSheet) { reqJson ->
            vm.createAlias(reqJson) { copyToClipboard(context, "Nythe Alias", it, "Alias created and copied: $it") }
        }
        ActiveSheet.FilterOptions -> FilterOptionsBottomSheet(snap.filter, vm::applyFilterOptions, vm::resetFilterOptions, vm::closeSheet)
        is ActiveSheet.ManageAlias -> aliases.find { it.id == sheet.aliasId }?.let { target ->
            val watchManager = remember(context) { AliasWatchManager(context) }
            var isWatched by remember(target.id) { mutableStateOf(false) }
            LaunchedEffect(target.id) { isWatched = watchManager.isWatched(target.id) }
            ManageAliasBottomSheet(
                alias = target, isWebSession = isWebSession, availableRecipients = defaults.availableRecipients, onDismiss = vm::closeSheet,
                onToggleEnabled = { vm.toggleAliasEnabled(target, it) }, onTogglePinned = { vm.toggleAliasPinned(target, it) },
                watched = isWatched,
                onToggleWatched = { en -> watchManager.setWatched(target.id, en).also { ok -> if (!ok && en) Toast.makeText(context, "Maximum 25 watched aliases", Toast.LENGTH_LONG).show() } },
                onUpdateMetadata = { d, f, r -> vm.updateAliasMetadata(target, d, f, r) },
                onPauseAlias = { v, u -> vm.pauseAlias(target.id, v, u) }, onUnpauseAlias = { vm.unpauseAlias(target.id) },
                onRestoreAlias = { vm.restoreAlias(target) }, onForgetAlias = { vm.forgetAlias(target) },
                onOpenSendFromAlias = { vm.openSheet(ActiveSheet.ReverseSend(target.name)) },
                onOpenWildcardGenerator = { vm.openSheet(ActiveSheet.WildcardGen(target)) },
                onRequestDelete = { vm.openSheet(ActiveSheet.ConfirmDelete(target)) }
            )
        }
        is ActiveSheet.WildcardGen -> WildcardGeneratorBottomSheet(sheet.alias, vm::closeSheet)
        is ActiveSheet.ReverseSend -> ReverseAliasSendBottomSheet(sheet.initialAlias, aliases.filter { it.enabled && !it.wildcard && it.deletedAt.isBlank() }.map { it.name }, vm::closeSheet)
        is ActiveSheet.ConfirmDelete -> NytheModernDialog("Delete Alias", "Move ${sheet.alias.name} to Trash? Incoming emails will be rejected and the alias can be restored within 90 days.", NytheIcons.Trash2, MaterialTheme.colorScheme.error, "Delete", isDestructive = true, onConfirm = { vm.deleteAliasConfirmed(sheet.alias) }, onDismiss = vm::closeSheet) {}
        ActiveSheet.ConfirmLogout -> NytheModernDialog("Sign Out & Clear Cache", "This clears your encrypted local session tokens and offline alias cache on this device.", NytheIcons.LogOut, MaterialTheme.colorScheme.error, "Sign Out", isDestructive = true, onConfirm = vm::logoutConfirmed, onDismiss = vm::closeSheet) {}
    }
}

@Composable
private fun NytheFlushHairlineBottomBar(currentTab: MainNavTab, isWebSession: Boolean, onSelectTab: (MainNavTab) -> Unit) {
    val scheme = MaterialTheme.colorScheme
    val reducedMotion = LocalReducedMotion.current
    Surface(color = scheme.surfaceContainerLow, modifier = Modifier.fillMaxWidth()) {
        Column(Modifier.windowInsetsPadding(WindowInsets.navigationBars)) {
            HorizontalDivider(thickness = 0.75.dp, color = scheme.outlineVariant)
            Row(Modifier.fillMaxWidth().height(58.dp), verticalAlignment = Alignment.CenterVertically) {
                MainNavTab.entries.forEach { tab ->
                    val selected = currentTab == tab
                    val locked = !isWebSession && (tab == MainNavTab.RECIPIENTS || tab == MainNavTab.RULES)
                    val indicatorWidth by animateDpAsState(if (selected) 28.dp else 0.dp, if (reducedMotion) snap() else tween(160), label = "nav_w_${tab.name}")
                    val tint by animateColorAsState(when { selected -> scheme.primary; locked -> scheme.outline; else -> scheme.onSurfaceVariant }, if (reducedMotion) snap() else tween(140), label = "nav_t_${tab.name}")
                    val src = remember { MutableInteractionSource() }
                    Box(Modifier.weight(1f).fillMaxHeight().clickable(src, null) { onSelectTab(tab) }, contentAlignment = Alignment.Center) {
                        Box(Modifier.align(Alignment.TopCenter).width(indicatorWidth).height(2.5.dp).clip(RoundedCornerShape(bottomStart = 2.dp, bottomEnd = 2.dp)).background(scheme.primary))
                        Column(horizontalAlignment = Alignment.CenterHorizontally, verticalArrangement = Arrangement.spacedBy(3.dp), modifier = Modifier.padding(top = 4.dp)) {
                            Box(contentAlignment = Alignment.TopEnd) {
                                Icon(if (selected) tab.selectedIcon else tab.icon, tab.label, tint = tint, modifier = Modifier.size(20.dp))
                                if (locked) Icon(NytheIcons.Lock, "Requires Web Session", tint = scheme.outline, modifier = Modifier.offset(6.dp, (-3).dp).size(10.dp))
                            }
                            Text(tab.label, fontSize = 12.sp, fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium, color = tint, maxLines = 1, softWrap = false, overflow = TextOverflow.Ellipsis)
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun NytheCompactTopBar(title: String, defaultDomain: String, userInitials: String, isWebSession: Boolean, onProfileClick: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    Surface(color = scheme.background, contentColor = scheme.onBackground, modifier = Modifier.fillMaxWidth()) {
        Row(Modifier.fillMaxWidth().windowInsetsPadding(WindowInsets.statusBars).height(54.dp).padding(start = 16.dp, end = 6.dp), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.SpaceBetween) {
            Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(10.dp), modifier = Modifier.weight(1f).clickable(onClick = onProfileClick)) {
                NytheBrandEmblem(size = 28.dp)
                Column(Modifier.weight(1f)) {
                    Text(title, style = MaterialTheme.typography.titleMedium, fontWeight = FontWeight.SemiBold, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                    if (defaultDomain.isNotBlank()) Text(if (isWebSession) "@$defaultDomain" else "@$defaultDomain · Lite", fontSize = 12.sp, fontFamily = FontFamily.Monospace, color = scheme.onSurfaceVariant, maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
            Box(Modifier.size(48.dp).clip(CircleShape).clickable(onClick = onProfileClick), contentAlignment = Alignment.Center) {
                Box(Modifier.size(32.dp).clip(CircleShape).background(scheme.surfaceContainerHigh).border(0.75.dp, scheme.outlineVariant, CircleShape), contentAlignment = Alignment.Center) {
                    Text(userInitials, fontSize = 12.sp, fontWeight = FontWeight.SemiBold, color = scheme.onSurface)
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
    val semantic = LocalNytheSemanticColors.current
    val chevronOrLock = if (isWebSession) NytheIcons.ChevronRight else NytheIcons.Lock
    NytheSheetScaffold("Command Hub", if (isWebSession) "Full Web Session · $aliasCount aliases" else "Access Key Lite · $aliasCount aliases", onDismiss = onDismiss) {
        Column(Modifier.fillMaxWidth(), verticalArrangement = Arrangement.spacedBy(12.dp)) {
            NytheCard(radius = 16.dp) {
                Row(Modifier.fillMaxWidth(), verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    Box(Modifier.size(42.dp).clip(CircleShape).background(scheme.surfaceContainerHigh).border(0.75.dp, scheme.outlineVariant, CircleShape), contentAlignment = Alignment.Center) {
                        Text(userInitials, style = MaterialTheme.typography.titleSmall, color = scheme.onSurface)
                    }
                    Column(Modifier.weight(1f)) {
                        Text(userAccount.email.ifBlank { defaultsState.defaultRecipient.ifBlank { "@${defaultsState.defaultDomain}" } }, style = MaterialTheme.typography.titleSmall, color = scheme.onSurface, maxLines = 1, overflow = TextOverflow.Ellipsis)
                        Text("@${defaultsState.defaultDomain} · ${if (isWebSession) userAccount.subStatus else "Access Key"}", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant)
                    }
                }
            }
            NytheSettingsGroupCard {
                NytheSectionRow("Send via Reverse Alias", "Compose outgoing mail from any active alias", NytheIcons.Send, NytheIcons.ChevronRight, iconTint = semantic.relay, grouped = true, onClick = onOpenReverseSend)
                NytheGroupDivider()
                NytheSectionRow("Trackers Report Decoder", "Decode removed email trackers locally in Rust", NytheIcons.ShieldCheck, NytheIcons.ChevronRight, iconTint = semantic.forwarded, grouped = true, onClick = onOpenTrackersReport)
                NytheGroupDivider()
                NytheSectionRow("Delivery & Bounce Logs", if (isWebSession) "Server health & RFC-3463 bounce analyzer" else "Requires Email or Passkey session", NytheIcons.Bug, chevronOrLock, iconTint = semantic.paused, grouped = true, enabled = isWebSession, onClick = onOpenDiagnostics)
                NytheGroupDivider()
                NytheSectionRow("Account, 2FA, Passkeys & CSV", if (isWebSession) "TOTP, passkeys, API keys & CSV backup" else "Requires Email or Passkey session", NytheIcons.User, chevronOrLock, iconTint = scheme.onSurface, grouped = true, enabled = isWebSession, onClick = onOpenAccount)
                NytheGroupDivider()
                NytheSectionRow("Service Announcements", "Updates from your relay server", NytheIcons.Megaphone, NytheIcons.ChevronRight, iconTint = semantic.relay, grouped = true, onClick = onOpenAnnouncements)
                NytheGroupDivider()
                NytheSectionRow("Sign Out & Clear Cache", "Wipe local credentials and offline cache", NytheIcons.LogOut, NytheIcons.ChevronRight, accentColor = scheme.error, grouped = true, onClick = onRequestLogout)
            }
            Text("$baseUrl · v${dev.nythe.app.BuildConfig.VERSION_NAME} · Carbon Slate v3", style = MaterialTheme.typography.bodySmall, color = scheme.onSurfaceVariant, textAlign = TextAlign.Center, modifier = Modifier.fillMaxWidth())
        }
    }
}
