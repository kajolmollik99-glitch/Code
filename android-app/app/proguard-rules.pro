# Proguard rules for Archive Manager
# Keep UniFFI-generated bindings and the Rust native library.

-keep class rust_archive_core.** { *; }
-keep class com.oc.archivemanager.** { *; }

# Keep native methods / JNI entry points used by UniFFI.
-keepclasseswithmembers class * {
    native <methods>;
}

# Compose / Compose compiler
-keep class androidx.compose.** { *; }
-keepclassmembers class androidx.compose.runtime.** { *; }

# FileProvider & support
-keep class androidx.core.content.FileProvider { *; }

-dontwarn rust_archive_core.**
-dontwarn io.flutter.**
