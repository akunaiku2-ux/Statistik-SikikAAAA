plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.serialization")
}
android {
    namespace = "id.statforge.engine.api"
    compileSdk {
        version = release(providers.gradleProperty("statforge.compileSdk").get().toInt()) {
            minorApiLevel = providers.gradleProperty("statforge.compileSdkMinor").get().toInt()
        }
    }
    defaultConfig { minSdk = providers.gradleProperty("statforge.minSdk").get().toInt() }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
dependencies {
    api("org.jetbrains.kotlinx:kotlinx-serialization-json:1.13.0")
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.11.0")
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.11.0")
    testImplementation("junit:junit:4.13.2")
}
