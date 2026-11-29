@file:Suppress("OPT_IN_IS_NOT_ENABLED", "EXPERIMENTAL_IS_NOT_ENABLED", "UNNECESSARY_OPT_IN")

package net.mailx.android.ui

import android.content.Intent
import android.os.Bundle
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.biometric.BiometricManager
import androidx.biometric.BiometricPrompt
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.EnterTransition
import androidx.compose.animation.ExitTransition
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.snap
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.BorderStroke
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
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.graphics.vector.ImageVector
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
import kotlinx.coroutines.launch
import net.mailx.android.core.SecurePrefsManager
import net.mailx.android.core.uniffi.AliasQuery
import net.mailx.android.core.uniffi.AliasRow
import net.mailx.android.core.uniffi.SessionCapability
import net.mailx.android.service.AliasWatchManager
import net.mailx.android.service.AliasWatchWorker
import net.mailx.android.ui.components.MailxBrandEmblem
import net.mailx.android.ui.components.MailxGroupDivider
import net.mailx.android.ui.components.MailxModernDialog
import net.mailx.android.ui.components.MailxPrimaryButton
import net.mailx.android.ui.components.MailxSettingsGroupCard
import net.mailx.android.ui.components.MailxSheetScaffold
import net.mailx.android.ui.model.*
import net.mailx.android.ui.screens.*
import net.mailx.android.ui.sheets.*
import net.mailx.android.ui.theme.LocalMailxSemanticColors
import net.mailx.android.ui.theme.LocalReducedMotion
import net.mailx.android.ui.theme.MailxIcons
import net.mailx.android.ui.theme.MailxTheme
import net.mailx.android.ui.viewmodel.MailxViewModel
import net.mailx.android.ui.viewmodel.MailxViewModelFactory
import net.mailx.android.widget.MailxWidgetUpdater
import org.json.JSONArray

class MainActivity : FragmentActivity() {
    companion object {
        const val EXTRA_QUICK_CREATE_ALIAS = "net.mailx.android.EXTRA_QUICK_CREATE_ALIAS"
    }

    private var appLocked by mutableStateOf(false)
    private var biometricEnabled by mutableStateOf(false)
    private var sessionConfigured by mutableStateOf(false)
    private var initialPrefsLoaded by mutableStateOf(false)
    private var promptShowing = false
    private var externalDocumentFlow = false
    private var pendingAliasId by mutableStateOf<String?>(null)
    private var pendingTrackersUrl by mutableStateOf<String?>(null)
    private var pendingQuickCreate by mutableStateOf(false)

    fun setExternalDocumentFlow(active: Boolean) {
        externalDocumentFlow = active
    }

    private lateinit var securePrefs: SecurePrefsManager

    private fun handleIncomingIntent(intent: Intent?) {
        if (intent == null) return
        intent.getStringExtra(AliasWatchWorker.EXTRA_WATCHED_ALIAS_ID)
            ?.takeIf { it.isNotBlank() }
            ?.let { pendingAliasId = it }

        if (intent.getBooleanExtra(EXTRA_QUICK_CREATE_ALIAS, false) ||
            intent.action == "net.mailx.android.action.QUICK_CREATE_ALIAS"
        ) {
            pendingQuickCreate = true
        }

        when (intent.action) {
            Intent.ACTION_VIEW -> {
                val uriStr = intent.data?.toString().orEmpty()
                if (uriStr.contains("trackers-report", ignoreCase = true)) {
                    pendingTrackersUrl = uriStr
                }
            }
            Intent.ACTION_SEND -> {
                val shared = intent.getStringExtra(Intent.EXTRA_TEXT).orEmpty().trim()
                if (shared.contains("trackers-report#", ignoreCase = true)) {
                    pendingTrackersUrl = shared
                }
            }
        }
    }

    private fun authenticate(afterSuccess: () -> Unit = { appLocked = false }) {
        if (promptShowing) return
        val authenticators = if (android.os.Build.VERSION.SDK_INT >= 30) {
            BiometricManager.Authenticators.BIOMETRIC_STRONG or
                BiometricManager.Authenticators.DEVICE_CREDENTIAL
        } else {
            BiometricManager.Authenticators.BIOMETRIC_WEAK
        }
        if (BiometricManager.from(this).canAuthenticate(authenticators) != BiometricManager.BIOMETRIC_SUCCESS) {
            android.widget.Toast.makeText(
                this,
                "Set up biometrics or device screen lock first",
                android.widget.Toast.LENGTH_LONG
            ).show()
            return
        }
        promptShowing = true
        val prompt = BiometricPrompt(
            this,
            ContextCompat.getMainExecutor(this),
            object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) {
                    promptShowing = false
                    afterSuccess()
                }

                override fun onAuthenticationError(errorCode: Int, errString: CharSequence) {
                    promptShowing = false
                }
            }
        )
        val info = BiometricPrompt.PromptInfo.Builder()
            .setTitle("Unlock Mailx")
            .setSubtitle("Confirm your identity to access private aliases")
            .setAllowedAuthenticators(authenticators)
        if (android.os.Build.VERSION.SDK_INT < 30) info.setNegativeButtonText("Cancel")
        prompt.authenticate(info.build())
    }

    private fun changeBiometric(enabled: Boolean) {
        authenticate {
            lifecycleScope.launch {
                runCatching {
                    securePrefs.writeValuesAndPersist(mapOf("biometric_enabled" to enabled))
                }.onSuccess {
                    biometricEnabled = enabled
                    appLocked = false
                }.onFailure {
                    android.widget.Toast.makeText(
                        this@MainActivity,
                        "Could not save app lock preference",
                        android.widget.Toast.LENGTH_LONG
                    ).show()
                }
            }
        }
    }

    override fun onStop() {
        super.onStop()
        if (biometricEnabled && sessionConfigured && !externalDocumentFlow) appLocked = true
    }

    override fun onResume() {
        super.onResume()
        if (appLocked && !promptShowing) window.decorView.post { if (appLocked) authenticate() }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        handleIncomingIntent(intent)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        if (android.os.Build.VERSION.SDK_INT >= 33) setRecentsScreenshotEnabled(false)
        handleIncomingIntent(intent)
        val prefs = SecurePrefsManager(this)
        securePrefs = prefs
        lifecycleScope.launch {
            prefs.dataFlow.collect { stored ->
                val bio = stored.optBoolean("biometric_enabled", false)
                val configured = stored.optString("bearer_token", "").trim().isNotEmpty()
                biometricEnabled = bio
                sessionConfigured = configured
                if (!initialPrefsLoaded) {
                    initialPrefsLoaded = true
                    appLocked = bio && configured
                    if (appLocked && !promptShowing) {
                        window.decorView.post { if (appLocked) authenticate() }
                    }
                } else if (!configured) {
                    appLocked = false
                }
            }
        }
        lifecycleScope.launch {
            val stored = runCatching { prefs.readDurableSnapshot() }.getOrNull()
            val enabled = stored?.optBoolean("alias_watch_enabled", false) == true
            val watched = prefs.getWatchedAliasIdsDurable()
            AliasWatchWorker.schedule(this@MainActivity, enabled && watched.isNotEmpty())
            if (android.os.Build.VERSION.SDK_INT >= 33 &&
                checkSelfPermission(android.Manifest.permission.POST_NOTIFICATIONS) !=
                android.content.pm.PackageManager.PERMISSION_GRANTED &&
                enabled
            ) {
                requestPermissions(arrayOf(android.Manifest.permission.POST_NOTIFICATIONS), 3401)
            }
        }

        setContent {
            val vm: MailxViewModel = viewModel(factory = MailxViewModelFactory(prefs))
            val themeState by vm.themeState.collectAsStateWithLifecycle()
            val systemDark = isSystemInDarkTheme()
            val useDarkTheme = when (themeState.darkModeMode) {
                1 -> true
                0 -> false
                else -> systemDark
            }

            MailxTheme(
                darkTheme = useDarkTheme,
                dynamicColor = themeState.dynamicColorEnabled,
                amoledDark = themeState.amoledDarkEnabled,
                accentPalette = themeState.accentPalette,
                expressiveMotion = themeState.expressiveMotionEnabled,
                reducedMotion = themeState.reducedMotionEnabled
            ) {
                Surface(
                    modifier = Modifier.fillMaxSize(),
                    color = MaterialTheme.colorScheme.background
                ) {
                    if (!initialPrefsLoaded) {
                        MailxLaunchScreen()
                    } else if (appLocked && sessionConfigured) {
                        VaultLockScreen(onUnlock = { authenticate() })
                    } else {
                        MailxAppScreen(
                            vm = vm,
                            biometricEnabled = biometricEnabled,
                            onToggleBiometric = ::changeBiometric,
                            requestedAliasId = pendingAliasId,
                            onAliasOpened = { pendingAliasId = null },
                            requestedTrackersUrl = pendingTrackersUrl,
                            onTrackersUrlConsumed = { pendingTrackersUrl = null },
                            requestedQuickCreate = pendingQuickCreate,
                            onQuickCreateConsumed = { pendingQuickCreate = false }
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun MailxLaunchScreen() {
    val scheme = MaterialTheme.colorScheme
    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(scheme.background)
            .windowInsetsPadding(WindowInsets.safeDrawing)
            .padding(24.dp),
        contentAlignment = Alignment.Center
    ) {
        MailxBrandEmblem(size = 132.dp)

        Column(
            modifier = Modifier
                .align(Alignment.BottomCenter)
                .padding(bottom = 24.dp),
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            Text(
                text = "Mailx",
                style = MaterialTheme.typography.titleMedium,
                fontWeight = FontWeight.SemiBold,
                letterSpacing = 0.6.sp,
                color = scheme.onSurface
            )
            Text(
                text = "RUST CORE · PRIVACY RELAY",
                fontSize = 12.sp,
                fontFamily = FontFamily.Monospace,
                letterSpacing = 1.2.sp,
                color = scheme.onSurfaceVariant
            )
        }
    }
}

@Composable
private fun VaultLockScreen(onUnlock: () -> Unit) {
    val scheme = MaterialTheme.colorScheme
    val reducedMotion = LocalReducedMotion.current
    val pulseScale = if (reducedMotion) {
        1f
    } else {
        val transition = rememberInfiniteTransition(label = "vault_ring")
        val anim by transition.animateFloat(
            initialValue = 0.96f,
            targetValue = 1.05f,
            animationSpec = infiniteRepeatable(
                animation = tween(1800),
                repeatMode = RepeatMode.Reverse
            ),
            label = "vault_ring_scale"
        )
        anim
    }

    Box(
        modifier = Modifier
            .fillMaxSize()
            .background(scheme.background)
            .windowInsetsPadding(WindowInsets.safeDrawing)
            .padding(24.dp),
        contentAlignment = Alignment.Center
    ) {
        Column(
            horizontalAlignment = Alignment.CenterHorizontally,
            verticalArrangement = Arrangement.spacedBy(18.dp)
        ) {
            Box(
                modifier = Modifier.size(132.dp),
                contentAlignment = Alignment.Center
            ) {
                Canvas(
                    modifier = Modifier
                        .fillMaxSize()
                        .graphicsLayer {
                            scaleX = pulseScale
                            scaleY = pulseScale
                        }
                ) {
                    drawCircle(
                        color = scheme.outlineVariant.copy(alpha = 0.55f),
                        radius = size.minDimension / 2f,
                        style = Stroke(width = 1.dp.toPx())
                    )
                    drawCircle(
                        color = scheme.outlineVariant.copy(alpha = 0.30f),
                        radius = size.minDimension / 2.45f,
                        style = Stroke(width = 0.75.dp.toPx())
                    )
                }
                MailxBrandEmblem(size = 96.dp)
            }

            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                verticalArrangement = Arrangement.spacedBy(4.dp)
            ) {
                Text(
                    text = "Mailx Vault Locked",
                    style = MaterialTheme.typography.titleLarge,
                    color = scheme.onSurface
                )
                Text(
                    text = "Hardware-backed encrypted session",
                    style = MaterialTheme.typography.bodySmall,
                    color = scheme.onSurfaceVariant
                )
            }

            MailxPrimaryButton(
                text = "Unlock with Biometrics",
                icon = MailxIcons.Lock,
                onClick = onUnlock
            )
        }
    }
}

@OptIn(ExperimentalMaterial3Api::class, ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun MailxAppScreen(
    vm: MailxViewModel,
    biometricEnabled: Boolean = false,
    onToggleBiometric: (Boolean) -> Unit = {},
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
    val durablePrefs by vm.prefs.dataFlow.collectAsStateWithLifecycle(initialValue = null)
    val aliasSearchEnabled = durablePrefs?.optBoolean("alias_search_enabled", false) ?: false
    val localScope = rememberCoroutineScope()

    val authState by vm.authState.collectAsStateWithLifecycle()
    val currentTab by vm.currentTab.collectAsStateWithLifecycle()
    val sessionCapability by vm.sessionCapability.collectAsStateWithLifecycle()
    val overviewSnapshot by vm.overviewSnapshot.collectAsStateWithLifecycle()
    val isQuickCreating by vm.isQuickCreating.collectAsStateWithLifecycle()
    val aliases by vm.aliases.collectAsStateWithLifecycle()
    val isLoading by vm.isLoadingAliases.collectAsStateWithLifecycle()
    val filterState by vm.filterState.collectAsStateWithLifecycle()
    val defaultsState by vm.defaultsState.collectAsStateWithLifecycle()
    val themeState by vm.themeState.collectAsStateWithLifecycle()
    val recipients by vm.recipients.collectAsStateWithLifecycle()
    val customDomains by vm.customDomains.collectAsStateWithLifecycle()
    val dnsConfig by vm.dnsConfig.collectAsStateWithLifecycle()
    val dnsCheckResults by vm.dnsCheckResults.collectAsStateWithLifecycle()
    val wildcardDomainInfo by vm.wildcardDomainInfo.collectAsStateWithLifecycle()
    val blocklist by vm.blocklist.collectAsStateWithLifecycle()
    val rules by vm.rules.collectAsStateWithLifecycle()
    val diagnosticLogs by vm.diagnosticLogs.collectAsStateWithLifecycle()
    val serverHealthStatus by vm.serverHealthStatus.collectAsStateWithLifecycle()
    val accessKeys by vm.accessKeys.collectAsStateWithLifecycle()
    val passkeys by vm.passkeys.collectAsStateWithLifecycle()
    val userAccount by vm.userAccount.collectAsStateWithLifecycle()
    val announcements by vm.announcements.collectAsStateWithLifecycle()
    val activeSheet by vm.activeSheet.collectAsStateWithLifecycle()
    val toastMessage by vm.toastMessage.collectAsStateWithLifecycle()

    val isWebSession = sessionCapability == SessionCapability.FULL_WEB
    val snackbarHostState = remember { SnackbarHostState() }

    LaunchedEffect(requestedAliasId, authState.isLoggedIn, aliases) {
        if (!requestedAliasId.isNullOrBlank() && authState.isLoggedIn &&
            aliases.any { it.id == requestedAliasId }
        ) {
            vm.selectTab(MainNavTab.ALIASES)
            vm.openSheet(ActiveSheet.ManageAlias(requestedAliasId))
            onAliasOpened()
        }
    }

    LaunchedEffect(requestedTrackersUrl, authState.isLoggedIn) {
        if (!requestedTrackersUrl.isNullOrBlank() && authState.isLoggedIn) {
            vm.openTrackersReportDeepLink(requestedTrackersUrl)
            onTrackersUrlConsumed()
        }
    }

    LaunchedEffect(requestedQuickCreate, authState.isLoggedIn) {
        if (requestedQuickCreate && authState.isLoggedIn) {
            onQuickCreateConsumed()
            vm.createQuickAlias { createdName ->
                copyToClipboard(
                    context,
                    "Mailx Alias",
                    createdName,
                    "Created & copied: $createdName"
                )
            }
        }
    }

    val canGoBack by vm.canGoBack.collectAsStateWithLifecycle()
    BackHandler(enabled = canGoBack) { vm.navigateBack() }

    LaunchedEffect(aliases, authState.isLoggedIn) {
        if (authState.isLoggedIn) {
            MailxWidgetUpdater.updateAll(context)
        }
    }

    LaunchedEffect(toastMessage) {
        toastMessage?.let { msg ->
            vm.clearToast()
            snackbarHostState.showSnackbar(
                message = msg,
                duration = SnackbarDuration.Short
            )
        }
    }

    val aliasLookup = remember(aliases) {
        runCatching {
            val rawArray = JSONArray().apply { aliases.forEach { put(it.rawJson) } }.toString()
            vm.syncAliasesToRustCore(rawArray)
        }
        aliases.associateBy { it.id }
    }

    val typedAliasPage = remember(aliasLookup, filterState) {
        val nowUnix = System.currentTimeMillis() / 1000L
        runCatching {
            vm.queryTypedAliasRows(
                AliasQuery(
                    chipKey = filterState.selectedChip,
                    searchQuery = filterState.searchQuery,
                    sortField = filterState.sortField.key,
                    sortDescending = filterState.sortDescending,
                    pinnedFirst = filterState.pinnedFirst
                ),
                nowUnix
            )
        }.getOrNull()
    }

    val aliasRowsById: Map<String, AliasRow> = remember(typedAliasPage) {
        typedAliasPage?.rows?.associateBy { it.id } ?: emptyMap()
    }

    val displayedAliases = remember(typedAliasPage, aliasLookup, aliases) {
        val rows = typedAliasPage?.rows
        if (rows != null) rows.mapNotNull { aliasLookup[it.id] } else aliases
    }

    LaunchedEffect(authState.isLoggedIn) {
        if (!authState.isLoggedIn) {
            net.mailx.android.service.AliasSearchIndex.clear(context)
            AliasWatchWorker.schedule(context, false)
        }
    }

    if (!authState.isLoggedIn) {
        SetupScreen(
            authState = authState,
            onBaseUrlChange = vm::updateBaseUrl,
            onLoginModeChange = vm::updateLoginMode,
            onEmailChange = vm::updateEmailInput,
            onPasswordChange = vm::updatePasswordInput,
            onOtpChange = vm::updateOtpInput,
            onDismissTotp = vm::dismissTotpDialog,
            onAccessKeyChange = vm::updateAccessKeyInput,
            onConnectWithCredentials = vm::connectWithCredentials,
            onConnectWithPasskey = vm::connectWithPasskey,
            onConnectWithAccessKey = vm::connectWithAccessKey,
            onInitiatePasswordReset = vm::initiatePasswordReset,
            onConfirmPasswordReset = vm::confirmPasswordReset
        )
        return
    }

    val userInitials = remember(userAccount.email, defaultsState.defaultRecipient, defaultsState.defaultDomain) {
        val src = userAccount.email.ifBlank {
            defaultsState.defaultRecipient.ifBlank { defaultsState.defaultDomain }
        }
        src.take(2).uppercase()
    }

    val showCompactFab = (currentTab == MainNavTab.HOME || currentTab == MainNavTab.ALIASES) &&
        overviewSnapshot.canCreateAlias

    Scaffold(
        containerColor = MaterialTheme.colorScheme.background,
        topBar = {
            MailxCompactTopBar(
                title = currentTab.label,
                defaultDomain = defaultsState.defaultDomain,
                userInitials = userInitials,
                isWebSession = isWebSession,
                onRefreshClick = { vm.refreshAllData(showIndicator = true) },
                onProfileClick = { vm.openSheet(ActiveSheet.ProfileMenu) }
            )
        },
        snackbarHost = {
            SnackbarHost(hostState = snackbarHostState) { data ->
                Snackbar(
                    snackbarData = data,
                    shape = RoundedCornerShape(12.dp),
                    containerColor = MaterialTheme.colorScheme.inverseSurface,
                    contentColor = MaterialTheme.colorScheme.inverseOnSurface
                )
            }
        },
        bottomBar = {
            MailxFlushHairlineBottomBar(
                currentTab = currentTab,
                isWebSession = isWebSession,
                onSelectTab = vm::selectTab
            )
        },
        floatingActionButton = {
            if (showCompactFab) {
                Surface(
                    onClick = { vm.openSheet(ActiveSheet.CreateAlias) },
                    shape = RoundedCornerShape(15.dp),
                    color = MaterialTheme.colorScheme.primary,
                    contentColor = MaterialTheme.colorScheme.onPrimary,
                    shadowElevation = 4.dp,
                    modifier = Modifier.size(48.dp)
                ) {
                    Box(contentAlignment = Alignment.Center) {
                        Icon(
                            imageVector = MailxIcons.Add,
                            contentDescription = "Create Alias",
                            modifier = Modifier.size(22.dp)
                        )
                    }
                }
            }
        }
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
        ) {
            AnimatedContent(
                targetState = currentTab,
                transitionSpec = {
                    if (reducedMotion) {
                        EnterTransition.None togetherWith ExitTransition.None
                    } else {
                        fadeIn(tween(150)).togetherWith(fadeOut(tween(110)))
                    }
                },
                label = "main_tab_transition"
            ) { targetTab ->
                when (targetTab) {
                    MainNavTab.HOME -> HomeDashboardTab(
                        snapshot = overviewSnapshot,
                        aliases = aliases,
                        aliasRowsById = aliasRowsById,
                        isLoading = isLoading,
                        isQuickCreating = isQuickCreating,
                        defaultDomain = defaultsState.defaultDomain,
                        defaultFormat = defaultsState.defaultFormat,
                        onRefresh = { vm.refreshAllData(showIndicator = true) },
                        onQuickCreateAlias = { callback ->
                            vm.createQuickAlias { createdName ->
                                copyToClipboard(
                                    context,
                                    "Mailx Alias",
                                    createdName,
                                    "Created & copied: $createdName"
                                )
                                callback(createdName)
                            }
                        },
                        onNavigateToFilter = vm::navigateToFilteredAliases,
                        onOpenTrackersReport = { vm.openSheet(ActiveSheet.TrackersReportSheet()) },
                        onOpenAccountSheet = { vm.openSheet(ActiveSheet.AccountSheet) },
                        onSelectAlias = { vm.openSheet(ActiveSheet.ManageAlias(it.id)) },
                        onCopyOrWildcard = { alias ->
                            if (alias.wildcard) {
                                vm.openSheet(ActiveSheet.WildcardGen(alias))
                            } else {
                                copyToClipboard(context, "Mailx Alias", alias.name)
                            }
                        },
                        onToggleEnabled = vm::toggleAliasEnabled,
                        onTogglePinned = vm::toggleAliasPinned,
                        onOpenCreateAlias = { vm.openSheet(ActiveSheet.CreateAlias) },
                        onRequestSwitchToWebSession = { vm.openSheet(ActiveSheet.ConfirmLogout) }
                    )

                    MainNavTab.ALIASES -> AliasesTab(
                        aliases = displayedAliases,
                        aliasRowsById = aliasRowsById,
                        isLoading = isLoading,
                        isWebSession = isWebSession,
                        filterState = filterState,
                        onRefresh = { vm.refreshAliases(showIndicator = true) },
                        onSearchQueryChange = vm::updateSearchQuery,
                        onSelectFilterChip = vm::selectFilterChip,
                        onOpenFilterSheet = { vm.openSheet(ActiveSheet.FilterOptions) },
                        onSelectAlias = { vm.openSheet(ActiveSheet.ManageAlias(it.id)) },
                        onCopyOrWildcard = { alias ->
                            if (alias.wildcard) {
                                vm.openSheet(ActiveSheet.WildcardGen(alias))
                            } else {
                                copyToClipboard(context, "Mailx Alias", alias.name)
                            }
                        },
                        onToggleEnabled = vm::toggleAliasEnabled,
                        onTogglePinned = vm::toggleAliasPinned,
                        onBulkSetEnabled = vm::bulkSetAliasesEnabled,
                        onBulkSetPinned = vm::bulkSetAliasesPinned,
                        onBulkDelete = vm::bulkDeleteAliases,
                        onBulkRestore = vm::bulkRestoreAliases,
                        onBulkForget = vm::bulkForgetAliases,
                        onOpenCreateSheet = { vm.openSheet(ActiveSheet.CreateAlias) }
                    )

                    MainNavTab.RECIPIENTS -> RecipientsTab(
                        aliases = aliases,
                        recipients = recipients,
                        customDomains = customDomains,
                        dnsConfig = dnsConfig,
                        dnsCheckResults = dnsCheckResults,
                        defaultsState = defaultsState,
                        isWebSession = isWebSession,
                        onRequestSwitchToWebSession = { vm.openSheet(ActiveSheet.ConfirmLogout) },
                        onAddRecipient = vm::addRecipient,
                        onSendRecipientOtp = vm::sendRecipientOtp,
                        onVerifyRecipientOtp = vm::verifyRecipientOtp,
                        onUpdateRecipientPgp = vm::updateRecipientPgp,
                        onDeleteRecipient = vm::deleteRecipient,
                        onAddCustomDomain = vm::addCustomDomain,
                        onVerifyDomainDns = vm::verifyDomainDns,
                        onUpdateCustomDomain = vm::updateCustomDomain,
                        onDeleteCustomDomain = vm::deleteCustomDomain,
                        onUpdateDefaultRecipient = vm::updateDefaultRecipient,
                        onUpdateDefaultDomain = vm::updateDefaultDomain,
                        onUpdateDefaultFormat = vm::updateDefaultFormat,
                        onSyncDefaults = { vm.syncServerDefaults(silent = false) }
                    )

                    MainNavTab.RULES -> RulesAndBlocklistTab(
                        rules = rules,
                        blocklist = blocklist,
                        recipients = recipients,
                        availableRecipients = defaultsState.availableRecipients,
                        isWebSession = isWebSession,
                        onRequestSwitchToWebSession = { vm.openSheet(ActiveSheet.ConfirmLogout) },
                        onSaveRule = vm::saveRule,
                        onToggleRuleActive = vm::toggleRuleActive,
                        onMoveRuleOrder = vm::moveRuleOrder,
                        onDeleteRule = vm::deleteRule,
                        onAddBlocklistItem = vm::addBlocklistItem,
                        onDeleteBlocklistItem = vm::deleteBlocklistItem,
                        onRefresh = {
                            vm.fetchRules()
                            vm.fetchBlocklist()
                        }
                    )

                    MainNavTab.SETTINGS -> SettingsTab(
                        baseUrl = authState.baseUrl,
                        isWebSession = isWebSession,
                        defaultsState = defaultsState,
                        themeState = themeState,
                        onUpdateDefaultDomain = vm::updateDefaultDomain,
                        onUpdateDefaultRecipient = vm::updateDefaultRecipient,
                        onUpdateDefaultFormat = vm::updateDefaultFormat,
                        onUpdateDefaultFromName = vm::updateDefaultFromName,
                        onUpdateIncludeMailxHeader = vm::updateIncludeMailxHeader,
                        onUpdateBlockTrackers = vm::updateBlockTrackers,
                        onUpdateUnsubscribeBehaviour = vm::updateUnsubscribeBehaviour,
                        onUpdateLogIssues = vm::updateLogIssues,
                        onUpdateDarkModeMode = vm::updateDarkModeMode,
                        onToggleDynamicColor = vm::toggleDynamicColor,
                        onToggleAmoledDark = vm::toggleAmoledDark,
                        onUpdateAccentPalette = vm::updateAccentPalette,
                        onToggleExpressiveMotion = vm::toggleExpressiveMotion,
                        onToggleReducedMotion = vm::toggleReducedMotion,
                        onSyncDefaults = { vm.syncServerDefaults(silent = false) },
                        onOpenReverseAliasTool = {
                            val firstActive = aliases.firstOrNull { it.enabled && !it.wildcard }?.name
                                ?: "example.alias@${defaultsState.defaultDomain}"
                            vm.openSheet(ActiveSheet.ReverseSend(firstActive))
                        },
                        onOpenTrackersReportSheet = { vm.openSheet(ActiveSheet.TrackersReportSheet()) },
                        onOpenDiagnosticsSheet = { vm.openSheet(ActiveSheet.DiagnosticsSheet) },
                        onOpenAccountSheet = { vm.openSheet(ActiveSheet.AccountSheet) },
                        onOpenAnnouncementsSheet = { vm.openSheet(ActiveSheet.AnnouncementsSheet) },
                        biometricEnabled = biometricEnabled,
                        onToggleBiometric = onToggleBiometric,
                        aliasSearchEnabled = aliasSearchEnabled,
                        onToggleAliasSearch = { enabled ->
                            localScope.launch {
                                runCatching {
                                    vm.prefs.writeValuesAndPersist(mapOf("alias_search_enabled" to enabled))
                                }
                                if (!enabled) net.mailx.android.service.AliasSearchIndex.clear(context)
                            }
                        },
                        onOpenBackupDialog = { showBackupDialog = true },
                        onRequestLogout = { vm.openSheet(ActiveSheet.ConfirmLogout) }
                    )
                }
            }
        }
    }

    if (showBackupDialog) SecurityBackupDialog(onDismiss = { showBackupDialog = false })

    LaunchedEffect(aliases, aliasSearchEnabled, authState.isLoggedIn) {
        if (aliasSearchEnabled && authState.isLoggedIn && aliases.isNotEmpty()) {
            net.mailx.android.service.AliasSearchIndex.replace(context, aliases)
        }
    }

    when (val sheet = activeSheet) {
        ActiveSheet.None -> Unit

        ActiveSheet.ProfileMenu -> MailxCommandBottomSheet(
            baseUrl = authState.baseUrl,
            isWebSession = isWebSession,
            defaultsState = defaultsState,
            userAccount = userAccount,
            aliasCount = aliases.size,
            userInitials = userInitials,
            onDismiss = vm::closeSheet,
            onOpenDiagnostics = { vm.openSheet(ActiveSheet.DiagnosticsSheet) },
            onOpenAccount = { vm.openSheet(ActiveSheet.AccountSheet) },
            onOpenAnnouncements = { vm.openSheet(ActiveSheet.AnnouncementsSheet) },
            onOpenTrackersReport = { vm.openSheet(ActiveSheet.TrackersReportSheet()) },
            onOpenReverseSend = {
                val firstActive = aliases.firstOrNull { it.enabled && !it.wildcard }?.name
                    ?: "example.alias@${defaultsState.defaultDomain}"
                vm.openSheet(ActiveSheet.ReverseSend(firstActive))
            },
            onRequestLogout = { vm.openSheet(ActiveSheet.ConfirmLogout) }
        )

        ActiveSheet.AccountSheet -> AccountBottomSheet(
            userAccount = userAccount,
            accessKeys = accessKeys,
            passkeys = passkeys,
            aliasCount = aliases.size,
            onDismiss = vm::closeSheet,
            onSendAccountOtp = vm::sendAccountVerificationOtp,
            onVerifyAccountOtp = vm::verifyAccountEmailOtp,
            onChangePassword = vm::changeAccountPassword,
            onChangeEmail = vm::changeAccountEmail,
            onInitiateTotp = vm::initiateTotpSetup,
            onConfirmTotp = vm::confirmTotpSetup,
            onDisableTotp = vm::disableTotp,
            onRegisterPasskey = vm::registerPasskeyCredential,
            onDeletePasskey = vm::deletePasskeyCredential,
            onCreateAccessKey = vm::createAccessKey,
            onClearNewAccessKeyToken = vm::clearNewlyCreatedAccessKeyToken,
            onDeleteAccessKey = vm::deleteAccessKey,
            onExportAliasesCsv = vm::exportAliasesCsv,
            onImportAliasesCsv = vm::importAliasesFromCsvText,
            onRequestDeleteAccount = vm::requestAccountDeletion,
            onConfirmDeleteAccount = vm::confirmAccountDeletion
        )

        is ActiveSheet.StepUpAuth -> StepUpAuthBottomSheet(
            pendingAction = sheet.action,
            hasPassword = userAccount.hasPassword,
            hasPasskeys = passkeys.isNotEmpty() || !userAccount.hasPassword,
            onVerifyPassword = { pwd -> vm.performStepUpWithPassword(pwd, sheet.action) },
            onVerifyPasskey = { ctx -> vm.performStepUpWithPasskey(ctx, sheet.action) },
            onDismiss = vm::closeSheet
        )

        ActiveSheet.DiagnosticsSheet -> DiagnosticsBottomSheet(
            logs = diagnosticLogs,
            logIssuesEnabled = defaultsState.logIssues,
            serverHealthStatus = serverHealthStatus,
            onCheckServerHealth = vm::checkServerHealth,
            onToggleLogIssues = vm::updateLogIssues,
            onFetchBounceFile = vm::fetchBounceLogFile,
            onDeleteAllLogs = vm::deleteAllDiagnosticLogs,
            onRefreshLogs = vm::fetchDiagnosticLogs,
            onDismiss = vm::closeSheet
        )

        ActiveSheet.AnnouncementsSheet -> AnnouncementsBottomSheet(
            announcements = announcements,
            onDismiss = vm::closeSheet
        )

        is ActiveSheet.TrackersReportSheet -> TrackersReportBottomSheet(
            initialUrl = sheet.initialUrl,
            onDismiss = vm::closeSheet
        )

        ActiveSheet.CreateAlias -> AddAliasBottomSheet(
            defaultsState = defaultsState,
            customDomains = customDomains,
            wildcardDomainInfo = wildcardDomainInfo,
            onFetchWildcardDomainInfo = vm::fetchWildcardDomainInfo,
            onDismiss = vm::closeSheet,
            onCreateAlias = { reqJson ->
                vm.createAlias(reqJson) { createdName ->
                    copyToClipboard(
                        context,
                        "Mailx Alias",
                        createdName,
                        "Alias created and copied: $createdName"
                    )
                }
            }
        )

        ActiveSheet.FilterOptions -> FilterOptionsBottomSheet(
            filterState = filterState,
            onApply = vm::applyFilterOptions,
            onReset = vm::resetFilterOptions,
            onDismiss = vm::closeSheet
        )

        is ActiveSheet.ManageAlias -> {
            val target = aliases.find { it.id == sheet.aliasId }
            if (target != null) {
                val watchManager = remember(context) { AliasWatchManager(context) }
                var isWatched by remember(target.id) { mutableStateOf(false) }
                LaunchedEffect(target.id) {
                    isWatched = watchManager.isWatched(target.id)
                }
                ManageAliasBottomSheet(
                    alias = target,
                    isWebSession = isWebSession,
                    availableRecipients = defaultsState.availableRecipients,
                    onDismiss = vm::closeSheet,
                    onToggleEnabled = { vm.toggleAliasEnabled(target, it) },
                    onTogglePinned = { vm.toggleAliasPinned(target, it) },
                    watched = isWatched,
                    onToggleWatched = { enabled ->
                        val updated = watchManager.setWatched(target.id, enabled)
                        if (!updated && enabled) {
                            android.widget.Toast.makeText(
                                context,
                                "Maximum 25 watched aliases",
                                android.widget.Toast.LENGTH_LONG
                            ).show()
                        }
                        updated
                    },
                    onUpdateMetadata = { desc, from, rec ->
                        vm.updateAliasMetadata(target, desc, from, rec)
                    },
                    onPauseAlias = { v, u -> vm.pauseAlias(target.id, v, u) },
                    onUnpauseAlias = { vm.unpauseAlias(target.id) },
                    onRestoreAlias = { vm.restoreAlias(target) },
                    onForgetAlias = { vm.forgetAlias(target) },
                    onOpenSendFromAlias = { vm.openSheet(ActiveSheet.ReverseSend(target.name)) },
                    onOpenWildcardGenerator = { vm.openSheet(ActiveSheet.WildcardGen(target)) },
                    onRequestDelete = { vm.openSheet(ActiveSheet.ConfirmDelete(target)) }
                )
            }
        }

        is ActiveSheet.WildcardGen -> WildcardGeneratorBottomSheet(
            wildcardAlias = sheet.alias,
            onDismiss = vm::closeSheet
        )

        is ActiveSheet.ReverseSend -> ReverseAliasSendBottomSheet(
            initialAliasName = sheet.initialAlias,
            availableAliases = aliases.filter { it.enabled && !it.wildcard }.map { it.name },
            onDismiss = vm::closeSheet
        )

        is ActiveSheet.ConfirmDelete -> MailxModernDialog(
            title = "Delete Alias",
            subtitle = "Move ${sheet.alias.name} to Trash? Incoming emails will be rejected and the alias can be restored within 90 days.",
            icon = MailxIcons.Trash2,
            iconTint = MaterialTheme.colorScheme.error,
            confirmText = "Delete",
            isDestructive = true,
            onConfirm = { vm.deleteAliasConfirmed(sheet.alias) },
            onDismiss = vm::closeSheet
        ) {}

        ActiveSheet.ConfirmLogout -> MailxModernDialog(
            title = "Sign Out & Clear Cache",
            subtitle = "This clears your encrypted local session tokens and offline alias cache on this device.",
            icon = MailxIcons.LogOut,
            iconTint = MaterialTheme.colorScheme.error,
            confirmText = "Sign Out",
            isDestructive = true,
            onConfirm = vm::logoutConfirmed,
            onDismiss = vm::closeSheet
        ) {}
    }
}

/**
 * Carbon Slate v3 Flush Hairline Bottom Bar (58dp):
 * Full-width edge-to-edge surface, 0.75dp top hairline, sliding 28x2.5dp top indicator,
 * 5 full untruncated 12sp labels, and lock indicator for Access Key Lite web-only tabs.
 */
@Composable
private fun MailxFlushHairlineBottomBar(
    currentTab: MainNavTab,
    isWebSession: Boolean,
    onSelectTab: (MainNavTab) -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val reducedMotion = LocalReducedMotion.current

    Surface(
        color = scheme.surfaceContainerLow,
        tonalElevation = 0.dp,
        shadowElevation = 0.dp,
        modifier = Modifier.fillMaxWidth()
    ) {
        Column(modifier = Modifier.windowInsetsPadding(WindowInsets.navigationBars)) {
            HorizontalDivider(
                thickness = 0.75.dp,
                color = scheme.outlineVariant
            )
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .height(58.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                MainNavTab.entries.forEach { tab ->
                    val selected = currentTab == tab
                    val locked = !isWebSession && (tab == MainNavTab.RECIPIENTS || tab == MainNavTab.RULES)

                    val indicatorWidth by animateDpAsState(
                        targetValue = if (selected) 28.dp else 0.dp,
                        animationSpec = if (reducedMotion) snap() else tween(160),
                        label = "nav_bar_line_${tab.name}"
                    )
                    val tint by animateColorAsState(
                        targetValue = when {
                            selected -> scheme.primary
                            locked -> scheme.outline
                            else -> scheme.onSurfaceVariant
                        },
                        animationSpec = if (reducedMotion) snap() else tween(140),
                        label = "nav_bar_tint_${tab.name}"
                    )

                    val interactionSource = remember { MutableInteractionSource() }
                    Box(
                        modifier = Modifier
                            .weight(1f)
                            .fillMaxHeight()
                            .clickable(
                                interactionSource = interactionSource,
                                indication = null,
                                onClick = { onSelectTab(tab) }
                            ),
                        contentAlignment = Alignment.Center
                    ) {
                        Box(
                            modifier = Modifier
                                .align(Alignment.TopCenter)
                                .width(indicatorWidth)
                                .height(2.5.dp)
                                .clip(RoundedCornerShape(bottomStart = 2.dp, bottomEnd = 2.dp))
                                .background(scheme.primary)
                        )

                        Column(
                            horizontalAlignment = Alignment.CenterHorizontally,
                            verticalArrangement = Arrangement.spacedBy(3.dp),
                            modifier = Modifier.padding(top = 4.dp)
                        ) {
                            Box(contentAlignment = Alignment.TopEnd) {
                                Icon(
                                    imageVector = if (selected) tab.selectedIcon else tab.icon,
                                    contentDescription = tab.label,
                                    tint = tint,
                                    modifier = Modifier.size(20.dp)
                                )
                                if (locked) {
                                    Icon(
                                        imageVector = MailxIcons.Lock,
                                        contentDescription = "Requires Web Session",
                                        tint = scheme.outline,
                                        modifier = Modifier
                                            .offset(x = 6.dp, y = (-3).dp)
                                            .size(10.dp)
                                    )
                                }
                            }
                            Text(
                                text = tab.label,
                                fontSize = 12.sp,
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
                                color = tint,
                                maxLines = 1,
                                softWrap = false,
                                overflow = TextOverflow.Ellipsis
                            )
                        }
                    }
                }
            }
        }
    }
}

/**
 * Carbon Slate v3 Compact Single-Row TopBar (50dp content height + status bar inset).
 * Clean, calm, >=48dp touch targets on the two right-hand actions (Sync + Command Hub Avatar).
 */
@Composable
private fun MailxCompactTopBar(
    title: String,
    defaultDomain: String,
    userInitials: String,
    isWebSession: Boolean,
    onRefreshClick: () -> Unit,
    onProfileClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val reducedMotion = LocalReducedMotion.current
    var refreshTapCount by remember { mutableIntStateOf(0) }
    val refreshRotation by animateFloatAsState(
        targetValue = refreshTapCount * 360f,
        animationSpec = if (reducedMotion) snap() else tween(420),
        label = "topbar_refresh_spin"
    )

    Surface(
        color = scheme.background,
        contentColor = scheme.onBackground,
        modifier = Modifier.fillMaxWidth()
    ) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .windowInsetsPadding(WindowInsets.statusBars)
                .height(54.dp)
                .padding(start = 16.dp, end = 6.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Row(
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(10.dp),
                modifier = Modifier
                    .weight(1f)
                    .clickable(onClick = onProfileClick)
            ) {
                Icon(
                    imageVector = MailxIcons.MailxMark,
                    contentDescription = "Mailx",
                    tint = scheme.primary,
                    modifier = Modifier.size(22.dp)
                )
                Column(modifier = Modifier.weight(1f)) {
                    Text(
                        text = title,
                        style = MaterialTheme.typography.titleMedium,
                        fontWeight = FontWeight.SemiBold,
                        color = scheme.onSurface,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                    if (defaultDomain.isNotBlank()) {
                        Text(
                            text = if (isWebSession) "@$defaultDomain" else "@$defaultDomain · Lite",
                            fontSize = 12.sp,
                            fontFamily = FontFamily.Monospace,
                            color = scheme.onSurfaceVariant,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                    }
                }
            }

            Row(verticalAlignment = Alignment.CenterVertically) {
                IconButton(
                    onClick = {
                        refreshTapCount++
                        onRefreshClick()
                    },
                    modifier = Modifier.size(48.dp)
                ) {
                    Icon(
                        imageVector = MailxIcons.Refresh,
                        contentDescription = "Sync now",
                        tint = scheme.onSurfaceVariant,
                        modifier = Modifier
                            .size(19.dp)
                            .graphicsLayer { rotationZ = refreshRotation }
                    )
                }

                Box(
                    modifier = Modifier
                        .size(48.dp)
                        .clip(CircleShape)
                        .clickable(onClick = onProfileClick),
                    contentAlignment = Alignment.Center
                ) {
                    Box(
                        modifier = Modifier
                            .size(32.dp)
                            .clip(CircleShape)
                            .background(scheme.surfaceContainerHigh)
                            .border(0.75.dp, scheme.outlineVariant, CircleShape),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = userInitials,
                            fontSize = 12.sp,
                            fontWeight = FontWeight.SemiBold,
                            color = scheme.onSurface
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun MailxCommandBottomSheet(
    baseUrl: String,
    isWebSession: Boolean,
    defaultsState: DefaultsUiState,
    userAccount: UiUserAccount,
    aliasCount: Int,
    userInitials: String,
    onDismiss: () -> Unit,
    onOpenDiagnostics: () -> Unit,
    onOpenAccount: () -> Unit,
    onOpenAnnouncements: () -> Unit,
    onOpenTrackersReport: () -> Unit,
    onOpenReverseSend: () -> Unit,
    onRequestLogout: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    val semantic = LocalMailxSemanticColors.current

    MailxSheetScaffold(
        title = "Command Hub",
        subtitle = if (isWebSession) "Full Web Session · $aliasCount aliases" else "Access Key Lite · $aliasCount aliases",
        onDismiss = onDismiss
    ) {
        Column(
            modifier = Modifier.fillMaxWidth(),
            verticalArrangement = Arrangement.spacedBy(12.dp)
        ) {
            Surface(
                shape = RoundedCornerShape(16.dp),
                color = scheme.surfaceContainer,
                border = BorderStroke(0.75.dp, scheme.outlineVariant),
                modifier = Modifier.fillMaxWidth()
            ) {
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .padding(14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(12.dp)
                ) {
                    Box(
                        modifier = Modifier
                            .size(42.dp)
                            .clip(CircleShape)
                            .background(scheme.surfaceContainerHigh)
                            .border(0.75.dp, scheme.outlineVariant, CircleShape),
                        contentAlignment = Alignment.Center
                    ) {
                        Text(
                            text = userInitials,
                            style = MaterialTheme.typography.titleSmall,
                            color = scheme.onSurface
                        )
                    }

                    Column(modifier = Modifier.weight(1f)) {
                        Text(
                            text = userAccount.email.ifBlank {
                                defaultsState.defaultRecipient.ifBlank { "@${defaultsState.defaultDomain}" }
                            },
                            style = MaterialTheme.typography.titleSmall,
                            color = scheme.onSurface,
                            maxLines = 1,
                            overflow = TextOverflow.Ellipsis
                        )
                        Text(
                            text = "@${defaultsState.defaultDomain} · ${if (isWebSession) userAccount.subStatus else "Access Key"}",
                            style = MaterialTheme.typography.bodySmall,
                            color = scheme.onSurfaceVariant
                        )
                    }
                }
            }

            MailxSettingsGroupCard {
                CompactMenuItemRow(
                    icon = MailxIcons.Send,
                    title = "Send via Reverse Alias",
                    subtitle = "Compose outgoing mail from any active alias",
                    iconTint = semantic.relay,
                    onClick = onOpenReverseSend
                )
                MailxGroupDivider()
                CompactMenuItemRow(
                    icon = MailxIcons.ShieldCheck,
                    title = "Trackers Report Decoder",
                    subtitle = "Decode removed email trackers locally in Rust",
                    iconTint = semantic.forwarded,
                    onClick = onOpenTrackersReport
                )
                MailxGroupDivider()
                CompactMenuItemRow(
                    icon = MailxIcons.Bug,
                    title = "Delivery & Bounce Logs",
                    subtitle = if (isWebSession) "Server health & RFC-3463 bounce analyzer" else "Requires Email or Passkey session",
                    iconTint = semantic.paused,
                    enabled = isWebSession,
                    onClick = onOpenDiagnostics
                )
                MailxGroupDivider()
                CompactMenuItemRow(
                    icon = MailxIcons.User,
                    title = "Account, 2FA, Passkeys & CSV",
                    subtitle = if (isWebSession) "TOTP, passkeys, API keys & CSV backup" else "Requires Email or Passkey session",
                    iconTint = scheme.onSurface,
                    enabled = isWebSession,
                    onClick = onOpenAccount
                )
                MailxGroupDivider()
                CompactMenuItemRow(
                    icon = MailxIcons.Megaphone,
                    title = "Service Announcements",
                    subtitle = "Updates from your Mailx instance",
                    iconTint = semantic.relay,
                    onClick = onOpenAnnouncements
                )
                MailxGroupDivider()
                CompactMenuItemRow(
                    icon = MailxIcons.LogOut,
                    title = "Sign Out & Clear Cache",
                    subtitle = "Wipe local credentials and offline cache",
                    iconTint = scheme.error,
                    titleColor = scheme.error,
                    onClick = onRequestLogout
                )
            }

            Text(
                text = "$baseUrl · Rust Core v0.5.0 · Carbon Slate v3",
                style = MaterialTheme.typography.bodySmall,
                color = scheme.onSurfaceVariant,
                textAlign = TextAlign.Center,
                modifier = Modifier.fillMaxWidth()
            )
        }
    }
}

@Composable
private fun CompactMenuItemRow(
    icon: ImageVector,
    title: String,
    subtitle: String,
    iconTint: Color = MaterialTheme.colorScheme.primary,
    titleColor: Color = MaterialTheme.colorScheme.onSurface,
    enabled: Boolean = true,
    onClick: () -> Unit
) {
    val scheme = MaterialTheme.colorScheme
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 56.dp)
            .clickable(enabled = enabled, onClick = onClick)
            .padding(horizontal = 14.dp, vertical = 11.dp),
        verticalAlignment = Alignment.CenterVertically
    ) {
        Surface(
            shape = RoundedCornerShape(10.dp),
            color = scheme.surfaceContainerHigh,
            modifier = Modifier.size(34.dp)
        ) {
            Box(contentAlignment = Alignment.Center) {
                Icon(
                    imageVector = if (enabled) icon else MailxIcons.Lock,
                    contentDescription = null,
                    tint = if (enabled) iconTint else scheme.outline,
                    modifier = Modifier.size(18.dp)
                )
            }
        }
        Spacer(modifier = Modifier.width(12.dp))
        Column(modifier = Modifier.weight(1f)) {
            Text(
                text = title,
                style = MaterialTheme.typography.titleSmall,
                color = if (enabled) titleColor else scheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Text(
                text = subtitle,
                style = MaterialTheme.typography.bodySmall,
                color = scheme.onSurfaceVariant,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
        Icon(
            imageVector = MailxIcons.ChevronRight,
            contentDescription = null,
            tint = scheme.onSurfaceVariant,
            modifier = Modifier.size(16.dp)
        )
    }
}

private fun copyToClipboard(
    context: android.content.Context,
    label: String,
    text: String,
    toastMsg: String = "Copied: $text"
) {
    val cm = context.getSystemService(android.content.Context.CLIPBOARD_SERVICE)
        as? android.content.ClipboardManager
    cm?.setPrimaryClip(android.content.ClipData.newPlainText(label, text))
    android.widget.Toast.makeText(context, toastMsg, android.widget.Toast.LENGTH_SHORT).show()
}
