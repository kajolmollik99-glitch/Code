package com.oc.archivemanager.ui

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import androidx.lifecycle.viewmodel.compose.viewModel
import com.oc.archivemanager.viewmodel.ArchiveViewModel
import com.oc.archivemanager.ui.theme.ArchiveManagerTheme
import rust_archive_core.ArchiveEntryInfo

@Composable
fun ArchiveBrowserScreen(
    archivePath: String,
    onBack: () -> Unit,
    onExtract: (String) -> Unit,
    onInfo: () -> Unit
) {
    val viewModel: ArchiveViewModel = viewModel()
    val state by viewModel.uiState.collectAsState()

    LaunchedEffect(archivePath) {
        viewModel.browse(archivePath)
        viewModel.refreshInfo(archivePath)
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = { Text(archivePath.takeLast(24)) },
                actions = {
                    IconButton(onClick = onInfo) { Icon(imageVector = Icons.Default.Info, contentDescription = "Info") }
                    IconButton(onClick = { onExtract(archivePath) }) {
                        Icon(imageVector = Icons.Default.Unarchive, contentDescription = "Extract")
                    }
                },
                navigationIcon = { IconButton(onClick = onBack) { Icon(imageVector = Icons.Default.ArrowBack, contentDescription = null) } }
            )
        }
    ) { padding ->
        Column(modifier = Modifier.padding(padding)) {
            state.info?.let { info ->
                Text(text = "Entries: ${info.entry_count} · Packed: ${info.packed_size} B · Unpacked: ${info.unpacked_size} B", style = MaterialTheme.typography.bodyMedium)
            }
            Spacer(modifier = Modifier.height(8.dp))
            if (state.loading) CircularProgressIndicator(modifier = Modifier.align(Alignment.CenterHorizontally))
            LazyColumn(
                modifier = Modifier.fillMaxSize(),
                contentPadding = padding
            ) {
                items(state.entries, key = { it.path }) { entry ->
                    Row(
                        modifier = Modifier.fillMaxWidth().clickable { /* select entry */ },
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        Icon(imageVector = if (entry.is_dir) Icons.Default.Folder else Icons.Default.InsertDriveFile, contentDescription = null)
                        Column {
                            Text(text = entry.path)
                            Text(text = "${entry.size} B", style = MaterialTheme.typography.bodySmall, color = MaterialTheme.colorScheme.onSurfaceVariant)
                        }
                    }
                }
            }
        }
    }
}
