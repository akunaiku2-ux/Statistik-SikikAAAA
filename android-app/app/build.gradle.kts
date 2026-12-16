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
        ndk {
            abiFilters += "arm64-v8a"
            // Opt in only for standalone UI testing on x86_64 emulators.
            if (providers.gradleProperty("statforge.includeEmulatorAbi").orNull == "true") abiFilters += "x86_64"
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
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.11.0")
}
