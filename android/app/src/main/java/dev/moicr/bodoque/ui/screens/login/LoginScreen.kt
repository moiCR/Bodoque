package dev.moicr.bodoque.ui.screens.login

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import dev.moicr.bodoque.R
import dev.moicr.bodoque.ui.components.BodoqueIconButton
import dev.moicr.bodoque.ui.components.BodoquePrimaryButton
import dev.moicr.bodoque.ui.components.FieldRadius
import dev.moicr.bodoque.ui.components.IntegratedField
import dev.moicr.bodoque.ui.theme.BodoqueTheme

@Composable
fun LoginScreen(
    viewModel: LoginViewModel,
    modifier: Modifier = Modifier,
) {
    val colors = BodoqueTheme.colors
    val focusManager = LocalFocusManager.current
    val badgeShape = RoundedCornerShape(16.dp)
    val badgeBorder = colors.primaryBorder.copy(alpha = if (colors.isDark) 0.38f else 0.24f)

    Box(
        modifier = modifier
            .fillMaxSize()
            .background(colors.background)
            .statusBarsPadding()
            .imePadding(),
    ) {
        BodoqueIconButton(
            iconRes = if (colors.isDark) R.drawable.ic_sun else R.drawable.ic_moon,
            contentDescription = "Cambiar tema",
            onClick = viewModel::toggleTheme,
            size = 38.dp,
            iconSize = 16.dp,
            modifier = Modifier
                .align(Alignment.TopEnd)
                .padding(top = 12.dp, end = 20.dp),
        )

        Column(
            modifier = Modifier
                .align(Alignment.Center)
                .fillMaxWidth()
                .widthIn(max = 400.dp)
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 24.dp, vertical = 32.dp),
        ) {
            Box(
                modifier = Modifier
                    .size(56.dp)
                    .clip(badgeShape)
                    .background(colors.primary.copy(alpha = if (colors.isDark) 0.34f else 0.14f))
                    .border(1.dp, badgeBorder, badgeShape),
                contentAlignment = Alignment.Center,
            ) {
                Icon(
                    painter = painterResource(R.drawable.ic_package),
                    contentDescription = "Bodoque",
                    tint = if (colors.isDark) colors.accent else colors.primary,
                    modifier = Modifier.size(26.dp),
                )
            }

            Spacer(modifier = Modifier.height(18.dp))

            Text(
                text = "Iniciar sesión",
                style = MaterialTheme.typography.displaySmall.copy(
                    fontSize = 34.sp,
                    lineHeight = 40.sp,
                    fontWeight = FontWeight.Bold,
                ),
                color = colors.titleForeground,
            )

            Spacer(modifier = Modifier.height(24.dp))

            Column(verticalArrangement = Arrangement.spacedBy(12.dp)) {
                IntegratedField(
                    label = "Usuario o correo",
                    value = viewModel.identifier,
                    onValueChange = viewModel::onIdentifierChange,
                    placeholder = "usuario@correo.com",
                    enabled = !viewModel.loading,
                    keyboardOptions = KeyboardOptions(
                        keyboardType = KeyboardType.Email,
                        imeAction = ImeAction.Next,
                    ),
                )

                IntegratedField(
                    label = "Contraseña",
                    value = viewModel.password,
                    onValueChange = viewModel::onPasswordChange,
                    placeholder = "••••••••",
                    isPassword = true,
                    enabled = !viewModel.loading,
                    keyboardOptions = KeyboardOptions(
                        keyboardType = KeyboardType.Password,
                        imeAction = ImeAction.Done,
                    ),
                    keyboardActions = KeyboardActions(
                        onDone = {
                            focusManager.clearFocus()
                            viewModel.submit()
                        },
                    ),
                )
            }

            Spacer(modifier = Modifier.height(16.dp))

            BodoquePrimaryButton(
                text = if (viewModel.loading) "Verificando..." else "Iniciar sesión",
                onClick = {
                    focusManager.clearFocus()
                    viewModel.submit()
                },
                loading = viewModel.loading,
                height = 52.dp,
                cornerRadius = FieldRadius,
                modifier = Modifier.fillMaxWidth(),
            )
        }
    }
}
