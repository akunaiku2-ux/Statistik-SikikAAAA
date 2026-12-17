plugins { kotlin("jvm") version "2.5.0" }

val bindings = providers.gradleProperty("bindingsDir").orNull ?: error("bindingsDir must point to generated UniFFI Kotlin")
val nativeLibrary = providers.gradleProperty("nativeLibraryDir").orNull ?: error("nativeLibraryDir must point to the host cdylib")

kotlin {
    jvmToolchain(21)
    sourceSets.main { kotlin.srcDir(bindings) }
}
dependencies {
    implementation("net.java.dev.jna:jna:5.18.1")
    testImplementation("junit:junit:4.13.2")
    testImplementation("org.json:json:20250107")
}
tasks.test {
    systemProperty("jna.library.path", nativeLibrary)
    systemProperty("statforge.fixtures", providers.gradleProperty("fixturesDir").get())
    systemProperty("statforge.oracleOutput", providers.gradleProperty("oracleOutput").get())
    systemProperty("statforge.olsFixtures", providers.gradleProperty("olsFixturesDir").get())
    systemProperty("statforge.olsOutput", providers.gradleProperty("olsOracleOutput").get())
    systemProperty("statforge.multiFixtures", providers.gradleProperty("multiFixturesDir").get())
    systemProperty("statforge.multiOutput", providers.gradleProperty("multiOracleOutput").get())
    testLogging { events("passed", "failed", "skipped") }
}
