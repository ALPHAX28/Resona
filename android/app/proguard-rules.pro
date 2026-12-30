# Keep Kotlin Serialization & Resona data models intact under R8
-keepattributes *Annotation*,InnerClasses,Signature,Exceptions
-keep,includedescriptorclasses class com.resona.music.model.** { *; }
-keepclassmembers class com.resona.music.model.** {
    *** Companion;
}
-keepclasseswithmembers class com.resona.music.model.** {
    kotlinx.serialization.KSerializer serializer(...);
}
-keepclassmembers class kotlinx.serialization.json.** {
    *** Companion;
}
-keepclasseswithmembers class kotlinx.serialization.json.** {
    kotlinx.serialization.KSerializer serializer(...);
}

# Keep ViewModels instantiated by reflection
-keep class * extends androidx.lifecycle.ViewModel {
    <init>(...);
}
-keep class * extends androidx.lifecycle.AndroidViewModel {
    <init>(...);
}

# Media3 & OkHttp optional classes
-dontwarn okhttp3.**
-dontwarn okio.**
-dontwarn javax.annotation.**
-dontwarn org.conscrypt.**
-dontwarn org.bouncycastle.**
-dontwarn org.openjsse.**
