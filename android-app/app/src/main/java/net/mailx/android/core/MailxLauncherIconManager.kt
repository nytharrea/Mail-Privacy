package net.mailx.android.core

import android.content.ComponentName
import android.content.Context
import android.content.pm.PackageManager
import net.mailx.android.ui.theme.MailxAppIcon

/**
 * Switches the active Android home-screen launcher icon by enabling the chosen
 * `<activity-alias>` first and then disabling all sibling aliases with `DONT_KILL_APP`.
 */
object MailxLauncherIconManager {

    fun isIconCurrentlyActive(context: Context, icon: MailxAppIcon): Boolean {
        val pm = context.packageManager
        val pkg = context.packageName
        return MailxAppIcon.entries.all { candidate ->
            val cn = ComponentName(pkg, "$pkg.${candidate.aliasClassName}")
            val state = pm.getComponentEnabledSetting(cn)
            val effectiveEnabled = when (state) {
                PackageManager.COMPONENT_ENABLED_STATE_ENABLED -> true
                PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                PackageManager.COMPONENT_ENABLED_STATE_DISABLED_USER,
                PackageManager.COMPONENT_ENABLED_STATE_DISABLED_UNTIL_USED -> false
                else -> candidate == MailxAppIcon.IVPN_CRIMSON
            }
            effectiveEnabled == (candidate == icon)
        }
    }

    /**
     * Synchronizes launcher `<activity-alias>` states to [icon].
     * Returns `true` if a component state change was issued, `false` if already synced or failed.
     */
    fun applyAppIcon(context: Context, icon: MailxAppIcon): Boolean {
        if (isIconCurrentlyActive(context, icon)) return false
        return runCatching {
            val pm = context.packageManager
            val pkg = context.packageName
            // Enable target alias FIRST so Android always observes an active LAUNCHER component.
            val targetCn = ComponentName(pkg, "$pkg.${icon.aliasClassName}")
            pm.setComponentEnabledSetting(
                targetCn,
                PackageManager.COMPONENT_ENABLED_STATE_ENABLED,
                PackageManager.DONT_KILL_APP
            )
            MailxAppIcon.entries.forEach { candidate ->
                if (candidate != icon) {
                    val otherCn = ComponentName(pkg, "$pkg.${candidate.aliasClassName}")
                    pm.setComponentEnabledSetting(
                        otherCn,
                        PackageManager.COMPONENT_ENABLED_STATE_DISABLED,
                        PackageManager.DONT_KILL_APP
                    )
                }
            }
            true
        }.getOrDefault(false)
    }
}
