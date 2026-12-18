package dev.moicr.bodoque.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.Crossfade
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInHorizontally
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutHorizontally
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.ViewModel
import androidx.lifecycle.ViewModelProvider
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.navigation.NavGraph.Companion.findStartDestination
import androidx.navigation.NavType
import androidx.navigation.compose.NavHost
import androidx.navigation.compose.composable
import androidx.navigation.compose.currentBackStackEntryAsState
import androidx.navigation.compose.rememberNavController
import androidx.navigation.navArgument
import dev.moicr.bodoque.AppContainer
import dev.moicr.bodoque.AuthState
import dev.moicr.bodoque.ui.components.BodoqueToaster
import dev.moicr.bodoque.ui.components.dock.DockMode
import dev.moicr.bodoque.ui.components.dock.FloatingDock
import dev.moicr.bodoque.ui.components.dock.TopRoute
import dev.moicr.bodoque.ui.screens.customerdetail.CustomerDetailScreen
import dev.moicr.bodoque.ui.screens.customerdetail.CustomerDetailViewModel
import dev.moicr.bodoque.ui.screens.customerdetail.CustomerTab
import dev.moicr.bodoque.ui.screens.customers.CustomersScreen
import dev.moicr.bodoque.ui.screens.customers.CustomersViewModel
import dev.moicr.bodoque.ui.screens.home.HomeScreen
import dev.moicr.bodoque.ui.screens.home.HomeViewModel
import dev.moicr.bodoque.ui.screens.invoices.InvoicesScreen
import dev.moicr.bodoque.ui.screens.invoices.InvoicesViewModel
import dev.moicr.bodoque.ui.screens.login.LoginScreen
import dev.moicr.bodoque.ui.screens.login.LoginViewModel
import dev.moicr.bodoque.ui.screens.products.ProductsScreen
import dev.moicr.bodoque.ui.screens.products.ProductsViewModel
import dev.moicr.bodoque.ui.screens.settings.SettingsIslandContent
import dev.moicr.bodoque.ui.screens.settings.SettingsViewModel
import dev.moicr.bodoque.ui.theme.BodoqueTheme
import kotlinx.coroutines.launch

@Composable
fun BodoqueRoot(container: AppContainer) {
    val authState by container.authState.collectAsStateWithLifecycle()
    val notifications by container.notificationStore.notifications.collectAsStateWithLifecycle()
    val isDark by container.sessionStore.isDarkMode.collectAsStateWithLifecycle(initialValue = true)
    val scope = rememberCoroutineScope()

    BodoqueTheme(darkTheme = isDark) {
        val colors = BodoqueTheme.colors
        Box(
            modifier = Modifier
                .fillMaxSize()
                .background(colors.background),
        ) {
            Crossfade(
                targetState = authState,
                animationSpec = tween(260),
                label = "auth_root_crossfade",
            ) { state ->
                when (state) {
                    AuthState.Restoring -> {
                        Box(
                            modifier = Modifier.fillMaxSize(),
                            contentAlignment = Alignment.Center,
                        ) {
                            CircularProgressIndicator(
                                color = colors.accent,
                                strokeWidth = 2.5.dp,
                            )
                        }
                    }

                    AuthState.Unauthenticated -> {
                        val loginViewModel = remember { LoginViewModel(container) }
                        LoginScreen(viewModel = loginViewModel)
                    }

                    is AuthState.Authenticated -> {
                        AuthenticatedShell(
                            container = container,
                            state = state,
                            isDark = isDark,
                            onToggleTheme = { dark ->
                                scope.launch { container.sessionStore.setDarkMode(dark) }
                            },
                            onLogout = {
                                scope.launch { container.logout() }
                            },
                        )
                    }
                }
            }

            BodoqueToaster(
                notifications = notifications,
                onDismiss = container.notificationStore::dismiss,
                modifier = Modifier.align(Alignment.TopCenter),
            )
        }
    }
}

@Suppress("UNCHECKED_CAST")
private inline fun <reified VM : ViewModel> vmFactory(crossinline creator: () -> VM): ViewModelProvider.Factory {
    return object : ViewModelProvider.Factory {
        override fun <T : ViewModel> create(modelClass: Class<T>): T = creator() as T
    }
}

@Composable
private fun AuthenticatedShell(
    container: AppContainer,
    state: AuthState.Authenticated,
    isDark: Boolean,
    onToggleTheme: (Boolean) -> Unit,
    onLogout: () -> Unit,
) {
    val navController = rememberNavController()
    val backStackEntry by navController.currentBackStackEntryAsState()
    val currentRoute = backStackEntry?.destination?.route ?: TopRoute.Home.route
    val customerDetailsMap by container.customerStore.details.collectAsStateWithLifecycle()

    var showSettings by remember { mutableStateOf(false) }
    var customerTab by remember(state.sessionGeneration) { mutableStateOf(CustomerTab.Overview) }
    val settingsVm: SettingsViewModel = viewModel(
        key = "settings_${state.sessionGeneration}",
        factory = vmFactory { SettingsViewModel(container) },
    )

    BackHandler(enabled = showSettings) {
        settingsVm.goBack(onDismiss = { showSettings = false })
    }

    val isCustomerDetail = currentRoute.startsWith("customer/")
    val activeCustomerId = backStackEntry?.arguments?.getString("customerId").orEmpty()
    val activeCustomerInvoicesCount = customerDetailsMap[activeCustomerId]?.invoices?.size ?: 0
    val activeTopRoute = TopRoute.entries.firstOrNull { currentRoute == it.route }
        ?: if (isCustomerDetail) TopRoute.Customers else TopRoute.Home
    val showDock = TopRoute.entries.any { it.route == currentRoute } || isCustomerDetail

    val navigateTop: (TopRoute) -> Unit = { target ->
        if (currentRoute != target.route) {
            navController.navigate(target.route) {
                popUpTo(navController.graph.findStartDestination().id) {
                    saveState = true
                }
                launchSingleTop = true
                restoreState = true
            }
        }
    }

    val openCustomer: (String) -> Unit = { customerId ->
        customerTab = CustomerTab.Overview
        navController.navigate("customer/$customerId")
    }

    val dockMode = if (isCustomerDetail) {
        DockMode.Customer(
            activeTab = customerTab,
            invoicesCount = activeCustomerInvoicesCount,
            onSelectTab = { customerTab = it },
            onBack = { navController.popBackStack() },
        )
    } else {
        DockMode.App(
            activeRoute = activeTopRoute,
            onNavigate = navigateTop,
            onOpenSettings = {
                settingsVm.openMenu()
                showSettings = true
            },
        )
    }

    Box(modifier = Modifier.fillMaxSize()) {
        NavHost(
            navController = navController,
            startDestination = TopRoute.Home.route,
            enterTransition = { fadeIn(tween(180)) },
            exitTransition = { fadeOut(tween(150)) },
        ) {
            composable(TopRoute.Home.route) { entry ->
                val vm: HomeViewModel = viewModel(
                    viewModelStoreOwner = entry,
                    factory = vmFactory { HomeViewModel(container) },
                )
                HomeScreen(
                    user = state.user,
                    viewModel = vm,
                    onOpenCustomer = openCustomer,
                )
            }

            composable(TopRoute.Customers.route) { entry ->
                val vm: CustomersViewModel = viewModel(
                    viewModelStoreOwner = entry,
                    factory = vmFactory { CustomersViewModel(container) },
                )
                CustomersScreen(
                    viewModel = vm,
                    onOpenCustomer = openCustomer,
                )
            }

            composable(
                route = "customer/{customerId}",
                arguments = listOf(navArgument("customerId") { type = NavType.StringType }),
                enterTransition = { fadeIn(tween(180)) + slideInHorizontally { it / 8 } },
                exitTransition = { fadeOut(tween(150)) + slideOutHorizontally { it / 8 } },
            ) { entry ->
                val customerId = entry.arguments?.getString("customerId").orEmpty()
                val vm: CustomerDetailViewModel = viewModel(
                    viewModelStoreOwner = entry,
                    key = "customer_$customerId",
                    factory = vmFactory { CustomerDetailViewModel(container, customerId) },
                )
                CustomerDetailScreen(
                    viewModel = vm,
                    activeTab = customerTab,
                    onSelectTab = { customerTab = it },
                )
            }

            composable(TopRoute.Invoices.route) { entry ->
                val vm: InvoicesViewModel = viewModel(
                    viewModelStoreOwner = entry,
                    factory = vmFactory { InvoicesViewModel(container) },
                )
                InvoicesScreen(
                    viewModel = vm,
                    onOpenCustomer = openCustomer,
                )
            }

            composable(TopRoute.Products.route) { entry ->
                val vm: ProductsViewModel = viewModel(
                    viewModelStoreOwner = entry,
                    factory = vmFactory { ProductsViewModel(container) },
                )
                ProductsScreen(viewModel = vm)
            }
        }

        AnimatedVisibility(
            visible = showDock || showSettings,
            enter = fadeIn(tween(180)) + slideInVertically { it / 2 },
            exit = fadeOut(tween(160)) + slideOutVertically { it / 2 },
            modifier = Modifier.fillMaxSize(),
        ) {
            FloatingDock(
                mode = dockMode,
                entranceKey = state.sessionGeneration,
                settingsOpen = showSettings,
                settingsView = settingsVm.view,
                isAdmin = state.user.role == "admin",
                onDismissSettings = {
                    showSettings = false
                    settingsVm.openMenu()
                },
                settingsContent = {
                    SettingsIslandContent(
                        user = state.user,
                        isDark = isDark,
                        viewModel = settingsVm,
                        onToggleTheme = onToggleTheme,
                        onLogout = onLogout,
                        onDismiss = {
                            showSettings = false
                            settingsVm.openMenu()
                        },
                    )
                },
            )
        }
    }
}
