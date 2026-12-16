package id.statforge.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.lifecycle.ViewModelProvider

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val isIndonesian = resources.configuration.locales[0].language in setOf("id", "in")
        val controller = ViewModelProvider(this)[WorkspaceViewModel::class.java].controller(isIndonesian)
        setContent {
            val state by controller.state.collectAsState()
            StatForgeTheme { StatForgeScreen(state, controller, isIndonesian) }
        }
    }
}
