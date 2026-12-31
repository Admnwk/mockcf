plugins {
    id("com.android.application")
    // o do Flutter vem depois do plugin do Android
    id("dev.flutter.flutter-gradle-plugin")
}

android {
    namespace = "io.github.admnwk.mockcf"
    compileSdk = flutter.compileSdkVersion
    ndkVersion = flutter.ndkVersion

    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_17
        targetCompatibility = JavaVersion.VERSION_17
    }

    defaultConfig {
        applicationId = "io.github.admnwk.mockcf"
        minSdk = flutter.minSdkVersion
        targetSdk = flutter.targetSdkVersion
        // a versao vem do pubspec.yaml
        versionCode = flutter.versionCode
        versionName = flutter.versionName
    }

    buildTypes {
        release {
            // chave de depuracao: serve para testar, nao para publicar
            signingConfig = signingConfigs.getByName("debug")
        }
    }
}

kotlin {
    compilerOptions {
        jvmTarget = org.jetbrains.kotlin.gradle.dsl.JvmTarget.JVM_17
    }
}

flutter {
    source = "../.."
}

// O nucleo em Rust compila junto, sempre: um pacote com a biblioteca velha pareceria certo. So' para os processadores pedidos
// ao Flutter (`--target-platform`); sem pedido, 64 bits de celular.
val processadores = mapOf("android-arm" to "armeabi-v7a", "android-arm64" to "arm64-v8a", "android-x64" to "x86_64")
val pedidos = (project.findProperty("target-platform") as String? ?: "android-arm64")
    .split(',').mapNotNull { processadores[it.trim()] }

// Com o pacote geral do Flutter, um aparelho de 32 bits instalaria e fecharia ao abrir, por falta do nucleo.
android.defaultConfig.ndk {
    abiFilters.clear()
    abiFilters.addAll(pedidos)
}

val bibliotecas: File = layout.buildDirectory.dir("nucleo").get().asFile
android.sourceSets.getByName("main").jniLibs.srcDir(bibliotecas)

val nucleo by tasks.registering(Exec::class) {
    description = "Compila a ponte e o nucleo em Rust (precisa do cargo-ndk)."
    workingDir = file("../../ponte")
    // o mesmo NDK do Flutter: do 28 em diante a biblioteca abre em aparelho com pagina de memoria de 16 KB
    val ndk = androidComponents.sdkComponents.ndkDirectory
    doFirst { environment("ANDROID_NDK_HOME", ndk.get().asFile.path) }
    commandLine(
        listOf("cargo", "ndk", "--platform", android.defaultConfig.minSdk.toString()) +
            pedidos.flatMap { listOf("-t", it) } +
            listOf("-o", bibliotecas.path, "build", "--release", "--locked"),
    )
}
tasks.named("preBuild") { dependsOn(nucleo) }
