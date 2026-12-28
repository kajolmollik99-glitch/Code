package com.oc.archivemanager.ui

import androidx.compose.foundation.layout.*
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.oc.archivemanager.viewmodel.ArchiveViewModel
import com.oc.archivemanager.ui.theme.ArchiveManagerTheme

@Composable
fun MainNavigator(
    initialArchiveUri: android.net.Uri? = null,
    onArchiveSelected: (String) -> Unit = {}
) {
    val viewModel: ArchiveViewModel = viewModel()
    var navRoute by remember { mutableStateOf("browser") }
    var currentPath by remember { mutableStateOf(initialArchiveUri?.path ?: "/storage/emulated/0") }

    when (navRoute) {
        "browser" -> BrowserScreen(
            path = currentPath,
            onPathChanged = { currentPath = it; navRoute = "browser" },
            onArchiveSelected = { p -> currentPath = p; navRoute = "archive" },
            onAdd = { /* open add sheet */ },
        )
        "archive" -> ArchiveBrowserScreen(
            archivePath = currentPath,
            onBack = { navRoute = "browser" },
            onExtract = { /* open extract sheet */ },
            onInfo = { /* open info */ },
        )
    }
}
