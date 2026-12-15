package com.music.spotui.data

import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.PowerManager
import android.provider.Settings

object BatteryOptimizationHelper {

    fun isIgnoringBatteryOptimization(context: Context): Boolean {
        val pm = context.getSystemService(Context.POWER_SERVICE) as PowerManager
        return pm.isIgnoringBatteryOptimizations(context.packageName)
    }

    fun buildRequestOptimizationIntent(context: Context): Intent =
        Intent(Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS).apply {
            data = Uri.parse("package:${context.packageName}")
        }

    fun buildAppSettingsIntent(context: Context): Intent =
        Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS).apply {
            data = Uri.parse("package:${context.packageName}")
        }

    fun getManufacturerTips(): Pair<String, String>? = when (Build.MANUFACTURER.lowercase()) {
        "xiaomi", "redmi", "poco" -> "Xiaomi / MIUI" to
            "Ajustes > Aplicaciones > Administrar aplicaciones > Spotin > Ahorro de batería > Sin restricciones"
        "huawei", "honor" -> "Huawei / EMUI" to
            "Ajustes > Aplicaciones > Aplicaciones > Spotin > Batería > Permitir actividad en segundo plano"
        "samsung" -> "Samsung / One UI" to
            "Ajustes > Aplicaciones > Spotin > Batería > Permitir actividad en segundo plano"
        "oneplus", "realme" -> "OnePlus / ColorOS" to
            "Ajustes > Aplicaciones > Spotin > Uso de la batería > Permitir actividad en segundo plano"
        "oppo" -> "OPPO / ColorOS" to
            "Ajustes > Aplicaciones > Spotin > Uso de la batería > Permitir actividad en segundo plano"
        "vivo" -> "Vivo / Funtouch" to
            "Ajustes > Aplicaciones > Spotin > Batería > Restricción en segundo plano > Sin restricciones"
        "sony" -> "Sony / Xperia" to
            "Ajustes > Aplicaciones > Spotin > Batería > Optimización de la batería > No optimizar"
        "nothing" -> "Nothing OS" to
            "Ajustes > Aplicaciones > Spotin > Batería > Sin restricciones"
        else -> null
    }
}
