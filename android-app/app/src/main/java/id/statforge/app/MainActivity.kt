package id.statforge.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.lifecycle.ViewModelProvider

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val isIndonesian = resources.configuration.locales[0].language in setOf("id", "in")
        val controller = ViewModelProvider(this)[WorkspaceViewModel::class.java].controller(isIndonesian)
        val preferences = getSharedPreferences("statforge_appearance", MODE_PRIVATE)
        setContent {
            val state by controller.state.collectAsState()
            var pureBlack by remember { mutableStateOf(preferences.getBoolean("pure_black", false)) }
            StatForgeTheme(pureBlack = pureBlack) {
                StatForgeScreen(state, controller, isIndonesian, pureBlack = pureBlack, onPureBlackChange = { enabled ->
                    pureBlack = enabled
                    preferences.edit().putBoolean("pure_black", enabled).apply()
                })
            }
        }
    }
}
