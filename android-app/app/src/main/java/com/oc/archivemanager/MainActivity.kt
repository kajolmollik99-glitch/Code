package com.oc.archivemanager

import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.core.content.ContextCompat
import androidx.core.os.BuildCompat
import androidx.lifecycle.viewmodel.compose.viewModel
import com.oc.archivemanager.ui.theme.ArchiveManagerTheme
import com.oc.archivemanager.ui.screens.MainNavigator

const val REQUEST_MANAGE_EXTERNAL_STORAGE = 1001

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            ArchiveManagerTheme {
                // Surface the archive (if any) that was tapped/shared into this app.
                val archiveUri = intent.data
                MainNavigator(initialArchiveUri = archiveUri)
            }
        }
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
    }

    /** Requests MANAGE_EXTERNAL_STORAGE on API 30+ when not already granted. */
    fun ensureStoragePermission() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            if (!Environment.isExternalStorageManager()) {
                val intent = Intent(Settings.ACTION_MANAGE_APP_ALL_FILES_ACCESS_PERMISSION)
                    .addCategory(Intent.CATEGORY_DEFAULT)
                    .setData(Uri.parse("package:${packageName}"))
                startActivityForResult(intent, REQUEST_MANAGE_EXTERNAL_STORAGE)
            }
        }
    }
}

// Environment helper kept inline to avoid an extra util file for one call.
private object Environment {
    @JvmStatic
    fun isExternalStorageManager(): Boolean {
        return if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            android.os.Environment.isExternalStorageManager
        } else {
            true
        }
    }
}
