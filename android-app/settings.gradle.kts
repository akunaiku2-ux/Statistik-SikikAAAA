pluginManagement { repositories { google(); mavenCentral(); gradlePluginPortal() } }
dependencyResolutionManagement {
    repositoriesMode.set(RepositoriesMode.FAIL_ON_PROJECT_REPOS)
    repositories { google(); mavenCentral() }
}
rootProject.name = "StatForge"
include(":app", ":engine-api", ":core-common", ":core-designsystem", ":feature-data-studio", ":feature-analyze", ":feature-canvas", ":feature-output")
if (file("engine-bridge").isDirectory) include(":engine-bridge")
