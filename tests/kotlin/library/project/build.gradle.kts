import org.gradle.api.tasks.testing.logging.TestExceptionFormat

plugins { kotlin("jvm") version "2.4.0" }

repositories {
    maven { url = uri(System.getenv("REPO")); content { includeGroup("dev.holdsup") } }
    mavenCentral { content { excludeGroup("dev.holdsup") } }
}

dependencies {
    implementation(fileTree("libs"))
    testImplementation("dev.holdsup:holdsup-kotlin:0.1.0")
    testImplementation("org.junit.jupiter:junit-jupiter:5.13.4")
    testRuntimeOnly("org.junit.platform:junit-platform-launcher")
}

tasks.test {
    useJUnitPlatform()
    // As on Windows. The library has to read what the engine says as UTF-8 by itself.
    defaultCharacterEncoding = "ISO-8859-1"
    testLogging { events("passed", "failed", "standardOut", "standardError"); exceptionFormat = TestExceptionFormat.FULL }
    if (System.getenv("REMEMBER") == null) {
        outputs.upToDateWhen { false }
        outputs.cacheIf { false }
    }
}
