import java.io.File

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.plugin.compose")
}
android {
    namespace = "id.statforge.app"
    compileSdk {
        version = release(providers.gradleProperty("statforge.compileSdk").get().toInt()) {
            minorApiLevel = providers.gradleProperty("statforge.compileSdkMinor").get().toInt()
        }
    }
    defaultConfig {
        applicationId = "id.statforge.app"
        minSdk = providers.gradleProperty("statforge.minSdk").get().toInt()
        targetSdk = providers.gradleProperty("statforge.targetSdk").get().toInt()
        versionCode = 1
        versionName = "0.1.0"
        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }
    buildTypes {
        release { ndk { abiFilters += "arm64-v8a" } }
        debug {
            // Default debug remains usable on emulators; candidate audits opt in.
            if (providers.gradleProperty("statforge.arm64Only").orNull == "true") {
                ndk { abiFilters += "arm64-v8a" }
            }
        }
    }
    buildFeatures { compose = true }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
dependencies {
    implementation(project(":engine-api"))
    implementation(project(":core-common"))
    implementation(project(":core-designsystem"))
    implementation(project(":feature-data-studio"))
    implementation(project(":feature-analyze"))
    implementation(project(":feature-canvas"))
    implementation(project(":feature-output"))
    if (findProject(":engine-bridge") != null) implementation(project(":engine-bridge"))
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.activity:activity-compose:1.13.0")
    implementation("androidx.lifecycle:lifecycle-viewmodel:2.11.1")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-android:1.11.0")
    androidTestImplementation(platform("androidx.compose:compose-bom:2026.12.00"))
    androidTestImplementation("androidx.compose.ui:ui-test-junit4")
    androidTestImplementation("androidx.test:runner:1.7.0")
    androidTestImplementation("androidx.test.ext:junit:1.3.0")
    debugImplementation("androidx.compose.ui:ui-test-manifest")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.11.0")
}

// Surface the focused grid diagnostic in the hosted job summary/annotations, not only in
// the downloadable Android test artifact. The instrumentation test logs a structured line;
// this finalizer reads logcat even if the test runner uninstalls the app afterward.
val reportGridFrameMetrics = tasks.register("reportGridFrameMetrics") {
    doLast {
        val requestedFilter = System.getenv("ANDROID_TEST_FILTER").orEmpty()
        if (requestedFilter.isNotEmpty() && "DataGridFrameMetricsTest" !in requestedFilter) {
            return@doLast
        }
        val adbResult = providers.exec {
            commandLine("adb", "logcat", "-d", "-s", "StatForgeGridMetrics:I")
            isIgnoreExitValue = true
        }
        val metricsLines = adbResult.standardOutput.asText.get().lineSequence()
            .mapNotNull { rawLine ->
                val marker = listOf("STATFORGE_GRID_FRAME_METRICS ", "STATFORGE_GRID_CONTROL_METRICS ")
                    .firstOrNull { it in rawLine }
                marker?.let { "$it${rawLine.substringAfter(it)}" }
            }
            .distinct()
            .toList()
        if (adbResult.result.get().exitValue == 0 && metricsLines.isNotEmpty()) {
            metricsLines.forEach { metricsLine ->
                logger.lifecycle("::notice title=Data grid frame metrics::$metricsLine")
                System.getenv("GITHUB_STEP_SUMMARY")?.let { summaryPath ->
                    File(summaryPath).appendText("### Data grid frame metrics\n\n`$metricsLine`\n\n")
                }
            }
        } else {
            logger.lifecycle("::warning title=Data grid frame metrics::No metrics line was found in emulator logcat.")
        }
    }
}

tasks.matching { it.name == "connectedDebugAndroidTest" }.configureEach {
    finalizedBy(reportGridFrameMetrics)
}
