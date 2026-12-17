plugins {
    id("com.android.library")
    id("org.jetbrains.kotlin.plugin.serialization")
}
android {
    namespace = "id.statforge.feature.analyze"
    compileSdk {
        version = release(providers.gradleProperty("statforge.compileSdk").get().toInt()) {
            minorApiLevel = providers.gradleProperty("statforge.compileSdkMinor").get().toInt()
        }
    }
    defaultConfig { minSdk = providers.gradleProperty("statforge.minSdk").get().toInt() }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
}
dependencies {
    implementation(project(":engine-api"))
    testImplementation("junit:junit:4.13.2")
}
