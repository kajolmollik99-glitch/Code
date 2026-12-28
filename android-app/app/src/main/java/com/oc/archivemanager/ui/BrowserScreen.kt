package com.oc.archivemanager.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.dp
import com.oc.archivemanager.R
import com.oc.archivemanager.viewmodel.ArchiveViewModel
import com.oc.archivemanager.ui.theme.ArchiveManagerTheme
import rust_archive_core.ArchiveEntryInfo

@Composable
fun BrowserScreen(
    path: String,
    onPathChanged: (String) -> Unit,
    onArchiveSelected: (String) -> Unit,
    onAdd: () -> Unit
) {
    val viewModel: ArchiveViewModel = androidx.lifecycle.viewmodel.compose.viewModel()
    val state by viewModel.uiState.collectAsState()
    var search by remember { mutableStateOf("") }

    val filtered = state.entries.filter { it.path.contains(search, ignoreCase = true) }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(text = path.takeLast(20).ifEmpty { path }) },
                actions = {
                    IconButton(onClick = onAdd) { Icon(imageVector = Icons.Default.Add, contentDescription = "Add") }
                }
            )
        },
        floatingActionButton = if (path.contains(".", ignoreCase = true)) null else {
            FloatingActionButton(onClick = onAdd) { Icon(imageVector = Icons.Default.Add, contentDescription = "Add") }
        }
    ) { padding ->
        Column(modifier = Modifier.padding(padding)) {
            TextField(
                value = search,
                onValueChange = { search = it },
                label = { Text("Search") },
                leadingIcon = { Icon(imageVector = Icons.Default.Search, contentDescription = null) },
                modifier = Modifier.fillMaxWidth()
            )
            Spacer(modifier = Modifier.height(8.dp))
            if (state.loading) {
                CircularProgressIndicator(modifier = Modifier.align(Alignment.CenterHorizontally))
            } else {
                state.error?.let { error ->
                    Text(text = error, color = MaterialTheme.colorScheme.error)
                }
                LazyColumn(
                    modifier = Modifier.fillMaxSize(),
                    contentPadding = padding
                ) {
                    items(filtered, key = { it.path }) { entry ->
                        val isArchive = listOf("zip", "7z", "rar", "tar", "gz", "bz2", "xz", "zst", "tgz")
                            .any { ext -> entry.path.lowercase().endsWith(".$ext") }
                        Row(
                            modifier = Modifier
                                .fillMaxWidth()
                                .clickable { if (isArchive) onArchiveSelected(entry.path) else onPathChanged(entry.path) },
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Icon(
                                imageVector = if (entry.is_dir) Icons.Default.Folder else Icons.Default.InsertDriveFile,
                                contentDescription = null
                            )
                            Column {
                                Text(text = entry.path.takeLastIf { it.contains('/') }?.substringAfterLast('/') ?: entry.path)
                                Text(
                                    text = "${entry.size} B${if (entry.encrypted) " · encrypted" else ""}",
                                    style = MaterialTheme.typography.bodySmall,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant
                                )
                            }
                        }
                    }
                }
            }
        }
    }
}

private fun String?.takeLastIf(predicate: (String) -> Boolean): String? =
    if (this != null && predicate(this)) this else null
