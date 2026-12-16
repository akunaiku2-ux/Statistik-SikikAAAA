package id.statforge.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue

class MainActivity : ComponentActivity() {
    private lateinit var controller: WorkspaceController
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val isIndonesian = resources.configuration.locales[0].language in setOf("id", "in")
        controller = WorkspaceController(isIndonesian)
        controller.start()
        setContent {
            val state by controller.state.collectAsState()
            StatForgeTheme { StatForgeScreen(state, controller, isIndonesian) }
        }
    }
    override fun onDestroy() {
        controller.close()
        super.onDestroy()
    }
}
