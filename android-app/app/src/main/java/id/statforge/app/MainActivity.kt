package id.statforge.app

import android.os.Bundle
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.produceState
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import id.statforge.engine.api.EngineGatewayLoader
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent {
            val status by produceState(R.string.loading) {
                value = withContext(Dispatchers.IO) {
                    try {
                        if (EngineGatewayLoader.load() == null) R.string.engine_missing else R.string.engine_ready
                    } catch (error: Exception) {
                        Log.e("StatForge", "Engine initialization failed", error)
                        R.string.engine_failed
                    } catch (error: LinkageError) {
                        Log.e("StatForge", "Engine linkage failed", error)
                        R.string.engine_failed
                    }
                }
            }
            MaterialTheme {
                Surface(modifier = Modifier.fillMaxSize()) {
                    Column(modifier = Modifier.safeDrawingPadding().padding(24.dp), verticalArrangement = Arrangement.Center) {
                        Text(stringResource(R.string.app_name), style = MaterialTheme.typography.headlineMedium)
                        Text(stringResource(status), style = MaterialTheme.typography.bodyLarge)
                    }
                }
            }
        }
    }
}
