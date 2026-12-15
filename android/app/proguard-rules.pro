# Spotin: shrink unused library code, but keep names so reflection-based libraries keep working.
-dontobfuscate
-ignorewarnings
-keepattributes Signature,InnerClasses,EnclosingMethod,*Annotation*,SourceFile,LineNumberTable

# Our code and the bundled YouTube/Spotify modules (serialization, WebView JS bridges, reflection)
-keep class com.music.** { *; }
-keep class com.metrolist.** { *; }

# YouTube extraction: NewPipe + its JavaScript engine use reflection heavily
-keep class org.schabi.newpipe.** { *; }
-keep class org.mozilla.javascript.** { *; }
-keep class org.mozilla.classfile.** { *; }

# Networking and JSON
-keep class io.ktor.** { *; }
-keep class kotlinx.serialization.** { *; }
-keepclassmembers class * { @kotlinx.serialization.Serializable *; }
-keep class org.brotli.** { *; }

# WebView JavaScript interfaces
-keepclassmembers class * { @android.webkit.JavascriptInterface <methods>; }
