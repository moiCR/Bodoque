package dev.moicr.bodoque.data.location

import android.Manifest
import android.annotation.SuppressLint
import android.content.Context
import android.content.pm.PackageManager
import android.location.Location
import android.location.LocationManager
import androidx.core.content.ContextCompat
import com.google.android.gms.location.LocationServices
import com.google.android.gms.location.Priority
import com.google.android.gms.tasks.CancellationTokenSource
import kotlinx.coroutines.suspendCancellableCoroutine
import kotlinx.coroutines.withTimeoutOrNull
import kotlin.coroutines.resume

data class Coordinates(
    val latitude: Double,
    val longitude: Double,
)

class LocationHelper(private val context: Context) {
    fun hasLocationPermission(): Boolean {
        val fine = ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.ACCESS_FINE_LOCATION,
        ) == PackageManager.PERMISSION_GRANTED
        val coarse = ContextCompat.checkSelfPermission(
            context,
            Manifest.permission.ACCESS_COARSE_LOCATION,
        ) == PackageManager.PERMISSION_GRANTED
        return fine || coarse
    }

    fun isLocationEnabled(): Boolean {
        val lm = context.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return false
        return lm.isLocationEnabled
    }

    @SuppressLint("MissingPermission")
    suspend fun fetchCurrentLocation(): Result<Coordinates> {
        if (!hasLocationPermission()) {
            return Result.failure(IllegalStateException("Permiso de ubicación no concedido"))
        }
        if (!isLocationEnabled()) {
            return Result.failure(IllegalStateException("Activa el GPS del dispositivo para capturar la ubicación"))
        }

        val fusedLoc = fetchFromFusedClient()
        if (fusedLoc != null) {
            return Result.success(Coordinates(fusedLoc.latitude, fusedLoc.longitude))
        }

        val fallbackLoc = fetchFromPlatformFallback()
        if (fallbackLoc != null) {
            return Result.success(Coordinates(fallbackLoc.latitude, fallbackLoc.longitude))
        }

        return Result.failure(IllegalStateException("No se pudo obtener la señal GPS actual. Intenta en un lugar más abierto."))
    }

    @SuppressLint("MissingPermission")
    private suspend fun fetchFromFusedClient(): Location? {
        val client = LocationServices.getFusedLocationProviderClient(context)
        val current = withTimeoutOrNull(12_000L) {
            suspendCancellableCoroutine<Location?> { cont ->
                val cts = CancellationTokenSource()
                cont.invokeOnCancellation { cts.cancel() }
                client.getCurrentLocation(Priority.PRIORITY_HIGH_ACCURACY, cts.token)
                    .addOnSuccessListener { loc ->
                        if (cont.isActive) cont.resume(loc)
                    }
                    .addOnFailureListener {
                        if (cont.isActive) cont.resume(null)
                    }
            }
        }
        if (current != null) return current

        return withTimeoutOrNull(3_000L) {
            suspendCancellableCoroutine<Location?> { cont ->
                client.lastLocation
                    .addOnSuccessListener { loc ->
                        if (cont.isActive) cont.resume(loc)
                    }
                    .addOnFailureListener {
                        if (cont.isActive) cont.resume(null)
                    }
            }
        }
    }

    @SuppressLint("MissingPermission")
    private fun fetchFromPlatformFallback(): Location? {
        val lm = context.getSystemService(Context.LOCATION_SERVICE) as? LocationManager ?: return null
        val providers = listOf(
            LocationManager.GPS_PROVIDER,
            LocationManager.NETWORK_PROVIDER,
            LocationManager.PASSIVE_PROVIDER,
        )
        return providers.mapNotNull { provider ->
            runCatching {
                if (lm.isProviderEnabled(provider)) lm.getLastKnownLocation(provider) else null
            }.getOrNull()
        }.maxByOrNull { it.time }
    }
}
