plugins {
    kotlin("jvm") version "2.4.0"
    `maven-publish`
}

group = "dev.holdsup"
version = "0.1.0"

repositories { mavenCentral() }

// For every JDK from 17, whichever one builds it.
java.targetCompatibility = JavaVersion.VERSION_17
kotlin.compilerOptions.jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
kotlin.sourceSets["main"].kotlin.srcDir(".").include("*.kt")

publishing {
    publications {
        create<MavenPublication>("maven") {
            from(components["java"])
            artifactId = "holdsup-kotlin"
            pom.licenses { license { name = "Apache-2.0" } }
        }
    }
}
