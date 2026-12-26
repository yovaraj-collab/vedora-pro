
// ---- Vedora Pro (added by scripts/prepare-android.sh) ----
val signingFile = rootProject.file("keystore.properties")

android {
    // Compress the code inside the APK: a much smaller download.
    packaging {
        jniLibs { useLegacyPackaging = true }
        dex { useLegacyPackaging = true }
    }

    val release = signingConfigs.create("vedora") {
        if (signingFile.exists()) {
            val props = Properties().apply { signingFile.inputStream().use { load(it) } }
            storeFile = file(props.getProperty("storeFile"))
            storePassword = props.getProperty("storePassword")
            keyAlias = props.getProperty("keyAlias")
            keyPassword = props.getProperty("keyPassword")
        }
    }
    buildTypes.getByName("release") {
        // Without a release key the APK still installs, signed with this machine's debug key.
        signingConfig = if (signingFile.exists()) release else signingConfigs.getByName("debug")
    }
}
