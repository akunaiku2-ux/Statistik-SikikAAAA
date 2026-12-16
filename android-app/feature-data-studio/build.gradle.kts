plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.compose")
}
android {
    namespace = "id.statforge.feature.data.studio"
    compileSdk {
        version = release(providers.gradleProperty("statforge.compileSdk").get().toInt()) {
            minorApiLevel = providers.gradleProperty("statforge.compileSdkMinor").get().toInt()
        }
    }
    defaultConfig { minSdk = providers.gradleProperty("statforge.minSdk").get().toInt() }
    buildFeatures { compose = true }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
dependencies {
    implementation(project(":engine-api"))
    implementation(platform("androidx.compose:compose-bom:2026.12.00"))
    implementation("androidx.compose.material3:material3")
    implementation("androidx.compose.foundation:foundation")
    testImplementation("junit:junit:4.13.2")
}
