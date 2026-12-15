package dev.moicr.bodoque.ui.components

import android.Manifest
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import dev.moicr.bodoque.data.location.LocationHelper
import dev.moicr.bodoque.data.location.NavigationHelper

@Composable
fun rememberLocationAction(
    locationHelper: LocationHelper,
    onPermissionDenied: () -> Unit,
    onGranted: () -> Unit,
): () -> Unit {
    val latestDenied by rememberUpdatedState(onPermissionDenied)
    val latestGranted by rememberUpdatedState(onGranted)

    val launcher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestMultiplePermissions(),
    ) { grants ->
        val granted = grants[Manifest.permission.ACCESS_FINE_LOCATION] == true ||
            grants[Manifest.permission.ACCESS_COARSE_LOCATION] == true
        if (granted) {
            latestGranted()
        } else {
            latestDenied()
        }
    }

    return remember(locationHelper) {
        {
            if (locationHelper.hasLocationPermission()) {
                latestGranted()
            } else {
                launcher.launch(
                    arrayOf(
                        Manifest.permission.ACCESS_FINE_LOCATION,
                        Manifest.permission.ACCESS_COARSE_LOCATION,
                    ),
                )
            }
        }
    }
}

@Composable
fun rememberPhoneCallAction(
    onCallError: (String) -> Unit,
): (String) -> Unit {
    val context = LocalContext.current
    val latestError by rememberUpdatedState(onCallError)
    var pendingPhone by remember { mutableStateOf<String?>(null) }

    val launcher = rememberLauncherForActivityResult(
        contract = ActivityResultContracts.RequestPermission(),
    ) { granted ->
        val phone = pendingPhone ?: return@rememberLauncherForActivityResult
        pendingPhone = null
        NavigationHelper.placePhoneCall(
            context = context,
            rawPhone = phone,
            useDirectCall = granted,
        ).onFailure { err ->
            latestError(err.message ?: "No se pudo iniciar la llamada")
        }
    }

    return remember(context) {
        { phone: String ->
            if (NavigationHelper.hasCallPermission(context)) {
                NavigationHelper.placePhoneCall(
                    context = context,
                    rawPhone = phone,
                    useDirectCall = true,
                ).onFailure { err ->
                    latestError(err.message ?: "No se pudo iniciar la llamada")
                }
            } else {
                pendingPhone = phone
                launcher.launch(Manifest.permission.CALL_PHONE)
            }
        }
    }
}
