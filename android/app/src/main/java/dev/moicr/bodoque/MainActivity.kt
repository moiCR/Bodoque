package dev.moicr.bodoque

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import dev.moicr.bodoque.ui.BodoqueRoot

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val container = (application as BodoqueApplication).container
        setContent {
            BodoqueRoot(container = container)
        }
    }
}
