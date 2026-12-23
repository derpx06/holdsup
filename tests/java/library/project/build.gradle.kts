plugins { java }

repositories {
  maven { url = uri(System.getenv("REPO")); content { includeGroup("holdsup") } }
  mavenCentral { content { excludeGroup("holdsup") } }
}

dependencies {
  testImplementation("holdsup:holdsup:0.1.0")
  testImplementation("org.junit.jupiter:junit-jupiter:5.13.4")
  testRuntimeOnly("org.junit.platform:junit-platform-launcher")
}

tasks.test {
  useJUnitPlatform()
  testLogging { events("passed", "failed"); exceptionFormat = org.gradle.api.tasks.testing.logging.TestExceptionFormat.FULL }
  if (System.getenv("REMEMBER") == null) {
    outputs.upToDateWhen { false }
    outputs.cacheIf { false }
  }
}
