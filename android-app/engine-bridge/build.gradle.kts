import org.gradle.api.tasks.Exec

plugins { id("com.android.library") }

val coreDir = rootProject.layout.projectDirectory.dir("../rust-core")
val coreLock = coreDir.file("Cargo.lock").asFile
// No native code is exposed until CORE has supplied a reproducible dependency resolution.
val nativeEnabled = coreDir.file("Cargo.toml").asFile.isFile && coreLock.isFile
val generatedKotlin = layout.buildDirectory.dir("generated/uniffi")
val generatedJni = layout.buildDirectory.dir("generated/jniLibs")

android {
    namespace = "id.statforge.bridge"
    compileSdk {
        version = release(providers.gradleProperty("statforge.compileSdk").get().toInt()) {
            minorApiLevel = providers.gradleProperty("statforge.compileSdkMinor").get().toInt()
        }
    }
    defaultConfig { minSdk = providers.gradleProperty("statforge.minSdk").get().toInt() }
    compileOptions { sourceCompatibility = JavaVersion.VERSION_17; targetCompatibility = JavaVersion.VERSION_17 }
    if (nativeEnabled) {
        sourceSets.getByName("main").jniLibs.srcDir(generatedJni.get().asFile)
    }
}
dependencies {
    implementation(project(":engine-api"))
    if (nativeEnabled) implementation("net.java.dev.jna:jna:5.18.1@aar")
    testImplementation("junit:junit:4.13.2")
}

kotlin {
    sourceSets.getByName("main").kotlin.apply {
        if (nativeEnabled) srcDirs("src/native/kotlin", generatedKotlin.get().asFile)
    }
    if (!nativeEnabled) sourceSets.getByName("test").kotlin.setSrcDirs(emptyList<String>())
}

if (nativeEnabled) {
    val verifyVersion = tasks.register<Exec>("verifyStatforgeBridgeVersion") {
        workingDir(rootProject.projectDir.parentFile)
        commandLine("python3", "scripts/check_bridge_version.py", "rust-core/Cargo.lock", "qa/bridge-bindgen/Cargo.toml")
    }
    val hostLibrary = tasks.register<Exec>("buildHostStatforge") {
        dependsOn(verifyVersion)
        workingDir(coreDir.asFile)
        commandLine("cargo", "build", "--locked", "-p", "stat-ffi")
    }
    val bindings = tasks.register<Exec>("generateStatforgeBindings") {
        dependsOn(hostLibrary)
        workingDir(coreDir.asFile)
        doFirst { generatedKotlin.get().asFile.mkdirs() }
        commandLine("cargo", "run", "--manifest-path", "../qa/bridge-bindgen/Cargo.toml", "--",
            "generate", "--library", "target/debug/libstatforge.so", "--language", "kotlin",
            "--no-format", "--out-dir", generatedKotlin.get().asFile.absolutePath)
    }
    val androidLib = tasks.register<Exec>("buildAndroidStatforge") {
        dependsOn(verifyVersion)
        workingDir(coreDir.asFile)
        environment("RUSTFLAGS", "-C link-arg=-Wl,-z,max-page-size=16384")
        val armOnly = providers.gradleProperty("statforge.arm64Only").orNull == "true"
        val targets = if (armOnly) listOf("-t", "arm64-v8a") else listOf("-t", "arm64-v8a", "-t", "x86_64")
        commandLine(listOf("cargo", "ndk") + targets + listOf("-o", generatedJni.get().asFile.absolutePath,
            "build", "--locked", "-p", "stat-ffi"))
    }
    tasks.named("preBuild").configure { dependsOn(bindings, androidLib) }
}
