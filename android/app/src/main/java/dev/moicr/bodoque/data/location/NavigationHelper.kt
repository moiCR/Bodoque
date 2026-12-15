package dev.moicr.bodoque.data.location

import android.Manifest
import android.content.ActivityNotFoundException
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import androidx.core.content.ContextCompat
import java.util.Locale

enum class NavigationApp(val label: String) {
    Waze("Waze"),
    GoogleMaps("Google Maps"),
}

object NavigationHelper {
    private const val WAZE_PACKAGE = "com.waze"
    private const val MAPS_PACKAGE = "com.google.android.apps.maps"

    fun formatCoordinates(latitude: Double, longitude: Double): String {
        return String.format(Locale.US, "%.5f, %.5f", latitude, longitude)
    }

    fun wazeUri(latitude: Double, longitude: Double): String {
        val lat = String.format(Locale.US, "%.6f", latitude)
        val lng = String.format(Locale.US, "%.6f", longitude)
        return "https://waze.com/ul?ll=$lat,$lng&navigate=yes"
    }

    fun googleMapsNavUri(latitude: Double, longitude: Double): String {
        val lat = String.format(Locale.US, "%.6f", latitude)
        val lng = String.format(Locale.US, "%.6f", longitude)
        return "google.navigation:q=$lat,$lng"
    }

    fun googleMapsWebUri(latitude: Double, longitude: Double): String {
        val lat = String.format(Locale.US, "%.6f", latitude)
        val lng = String.format(Locale.US, "%.6f", longitude)
        return "https://www.google.com/maps/dir/?api=1&destination=$lat,$lng"
    }

    fun sanitizePhoneForTel(raw: String): String {
        val trimmed = raw.trim()
        if (trimmed.isEmpty()) return ""
        val sb = StringBuilder()
        trimmed.forEachIndexed { index, ch ->
            if (ch == '+' && index == 0) {
                sb.append('+')
            } else if (ch in '0'..'9') {
                sb.append(ch)
            }
        }
        return sb.toString()
    }

    fun hasCallPermission(context: Context): Boolean {
        return ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.CALL_PHONE,
        ) == PackageManager.PERMISSION_GRANTED
    }

    fun openNavigation(
        context: Context,
        app: NavigationApp,
        latitude: Double,
        longitude: Double,
    ): Result<Unit> {
        return runCatching {
            val (primaryUri, pkg, fallbackUri) = when (app) {
                NavigationApp.Waze -> Triple(
                    wazeUri(latitude, longitude),
                    WAZE_PACKAGE,
                    wazeUri(latitude, longitude),
                )
                NavigationApp.GoogleMaps -> Triple(
                    googleMapsNavUri(latitude, longitude),
                    MAPS_PACKAGE,
                    googleMapsWebUri(latitude, longitude),
                )
            }

            val targetedIntent = Intent(Intent.ACTION_VIEW, Uri.parse(primaryUri)).apply {
                setPackage(pkg)
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }

            try {
                context.startActivity(targetedIntent)
            } catch (_: ActivityNotFoundException) {
                val browserFallback = Intent(Intent.ACTION_VIEW, Uri.parse(fallbackUri)).apply {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                }
                context.startActivity(browserFallback)
            }
        }
    }

    fun placePhoneCall(
        context: Context,
        rawPhone: String,
        useDirectCall: Boolean,
    ): Result<Unit> {
        val cleanPhone = sanitizePhoneForTel(rawPhone)
        if (cleanPhone.isEmpty()) {
            return Result.failure(IllegalArgumentException("El cliente no tiene un número de teléfono válido"))
        }

        val telUri = Uri.parse("tel:$cleanPhone")
        return runCatching {
            val action = if (useDirectCall && hasCallPermission(context)) {
                Intent.ACTION_CALL
            } else {
                Intent.ACTION_DIAL
            }
            val intent = Intent(action, telUri).apply {
                addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
            }
            try {
                context.startActivity(intent)
            } catch (_: SecurityException) {
                val dialFallback = Intent(Intent.ACTION_DIAL, telUri).apply {
                    addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                }
                context.startActivity(dialFallback)
            }
        }
    }
}
