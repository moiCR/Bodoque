import java.security.SecureRandom
import java.util.Properties

plugins {
    alias(libs.plugins.android.application)
    alias(libs.plugins.kotlin.compose)
    alias(libs.plugins.kotlin.serialization)
}

fun parseDotEnvText(raw: String?): Map<String, String> {
    if (raw.isNullOrBlank()) return emptyMap()
    val map = mutableMapOf<String, String>()
    for (rawLine in raw.lineSequence()) {
        val line = rawLine.trim()
        if (line.isEmpty() || line.startsWith("#")) continue
        val idx = line.indexOf('=')
        if (idx <= 0) continue
        val key = line.substring(0, idx).trim()
        var value = line.substring(idx + 1).trim()
        if ((value.startsWith('"') && value.endsWith('"') && value.length >= 2) ||
            (value.startsWith('\'') && value.endsWith('\'') && value.length >= 2)
        ) {
            value = value.substring(1, value.length - 1)
        }
        if (key.isNotEmpty()) {
            map[key] = value
        }
    }
    return map
}

fun resolveConfigValue(
    key: String,
    envProvider: Provider<String>,
    vararg dotEnvs: Map<String, String>,
): String? {
    val envVal = envProvider.orNull?.trim()?.takeIf { it.isNotEmpty() && !it.startsWith("op://") }
    if (envVal != null) return envVal
    for (map in dotEnvs) {
        val v = map[key]?.trim()?.takeIf { it.isNotEmpty() && !it.startsWith("op://") }
        if (v != null) return v
    }
    return null
}

abstract class GenerateAppSecretsTask : DefaultTask() {
    @get:Input
    abstract val appSecretInput: Property<String>

    @get:Input
    abstract val apiBaseUrlInput: Property<String>

    @get:OutputDirectory
    abstract val outputDir: DirectoryProperty

    @TaskAction
    fun generate() {
        val secret = appSecretInput.get()
        val apiBaseUrl = apiBaseUrlInput.get().trimEnd('/')

        val secretBytes = secret.toByteArray(Charsets.UTF_8)
        val rng = SecureRandom()
        val mask = ByteArray(secretBytes.size).also { rng.nextBytes(it) }
        val cipher = ByteArray(secretBytes.size) { i ->
            val salt = ((i * 0x9E) + 0x37) and 0xFF
            (secretBytes[i].toInt() xor mask[i].toInt() xor salt).toByte()
        }

        val cipherLiterals = cipher.joinToString(", ") { "(${it.toInt()}).toByte()" }
        val maskLiterals = mask.joinToString(", ") { "(${it.toInt()}).toByte()" }

        val outFile = outputDir.get().file("dev/moicr/bodoque/data/api/AppSecrets.kt").asFile
        outFile.parentFile.mkdirs()
        outFile.writeText(
            """
            package dev.moicr.bodoque.data.api

            object AppSecrets {
                const val DEFAULT_API_BASE_URL: String = "${apiBaseUrl.replace("\"", "\\\"")}"

                private val secretCipher: ByteArray = byteArrayOf($cipherLiterals)
                private val secretMask: ByteArray = byteArrayOf($maskLiterals)

                fun revealAppSecret(): ByteArray {
                    val out = ByteArray(secretCipher.size)
                    for (i in secretCipher.indices) {
                        val salt = ((i * 0x9E) + 0x37) and 0xFF
                        out[i] = (secretCipher[i].toInt() xor secretMask[i].toInt() xor salt).toByte()
                    }
                    return out
                }
            }
            """.trimIndent() + "\n"
        )
    }
}

val generatedSecretsDir = layout.buildDirectory.dir("generated/source/bodoqueSecrets/main")
val androidDotEnvText = providers.fileContents(rootProject.layout.projectDirectory.file(".env")).asText
val appDotEnvText = providers.fileContents(rootProject.layout.projectDirectory.file("../app/.env")).asText
val envSecretProvider = providers.environmentVariable("APP_SECRET")
val envApiUrlProvider = providers.environmentVariable("API_BASE_URL")

val androidDotEnv = parseDotEnvText(androidDotEnvText.orNull)
val appDotEnv = parseDotEnvText(appDotEnvText.orNull)
val resolvedSecret = resolveConfigValue("APP_SECRET", envSecretProvider, androidDotEnv, appDotEnv)
    ?: "dev-only-app-secret-change-me-32b"
val resolvedApiBaseUrl = resolveConfigValue("API_BASE_URL", envApiUrlProvider, androidDotEnv, appDotEnv)
    ?: "http://10.0.2.2:3000"

val keystorePropertiesFile = rootProject.file("keystore.properties")
val keystoreProperties = Properties().apply {
    if (keystorePropertiesFile.exists()) {
        keystorePropertiesFile.inputStream().use { load(it) }
    }
}

val generateAppSecrets by tasks.registering(GenerateAppSecretsTask::class) {
    appSecretInput.set(resolvedSecret)
    apiBaseUrlInput.set(resolvedApiBaseUrl)
    outputDir.set(generatedSecretsDir)
}

android {
    namespace = "dev.moicr.bodoque"
    compileSdk {
        version = release(37)
    }

    defaultConfig {
        applicationId = "dev.moicr.bodoque"
        minSdk = 28
        targetSdk = 37
        versionCode = 1
        versionName = "1.0"

        testInstrumentationRunner = "androidx.test.runner.AndroidJUnitRunner"
    }

    signingConfigs {
        if (keystorePropertiesFile.exists()) {
            create("release") {
                storeFile = rootProject.file(keystoreProperties.getProperty("storeFile"))
                storePassword = keystoreProperties.getProperty("storePassword")
                keyAlias = keystoreProperties.getProperty("keyAlias")
                keyPassword = keystoreProperties.getProperty("keyPassword")
            }
        }
    }

    buildTypes {
        release {
            if (keystorePropertiesFile.exists()) {
                signingConfig = signingConfigs.getByName("release")
            }
            optimization {
                enable = false
            }
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_11
        targetCompatibility = JavaVersion.VERSION_11
    }
    buildFeatures {
        compose = true
        buildConfig = true
    }
    sourceSets {
        getByName("main") {
            kotlin.directories.add(generatedSecretsDir.get().asFile.absolutePath)
        }
    }
}

tasks.named("preBuild").configure {
    dependsOn(generateAppSecrets)
}

dependencies {
    implementation(platform(libs.androidx.compose.bom))
    implementation(libs.androidx.activity.compose)
    implementation(libs.androidx.compose.material3)
    implementation(libs.androidx.compose.ui)
    implementation(libs.androidx.compose.ui.graphics)
    implementation(libs.androidx.compose.ui.tooling.preview)
    implementation(libs.androidx.core.ktx)
    implementation(libs.androidx.lifecycle.runtime.ktx)
    implementation(libs.androidx.lifecycle.runtime.compose)
    implementation(libs.androidx.lifecycle.viewmodel.compose)
    implementation(libs.androidx.navigation.compose)
    implementation(libs.androidx.datastore.preferences)
    implementation(libs.okhttp)
    implementation(libs.kotlinx.serialization.json)
    implementation(libs.kotlinx.coroutines.android)
    implementation(libs.play.services.location)
    testImplementation(libs.junit)
    testImplementation(libs.kotlinx.coroutines.test)
    androidTestImplementation(platform(libs.androidx.compose.bom))
    androidTestImplementation(libs.androidx.compose.ui.test.junit4)
    androidTestImplementation(libs.androidx.espresso.core)
    androidTestImplementation(libs.androidx.junit)
    debugImplementation(libs.androidx.compose.ui.test.manifest)
    debugImplementation(libs.androidx.compose.ui.tooling)
}
