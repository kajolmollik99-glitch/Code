package com.oc.archivemanager.viewmodel

import android.app.Application
import android.net.Uri
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import androidx.lifecycle.LiveData
import androidx.lifecycle.MutableLiveData
import androidx.lifecycle.asLiveData
import kotlinx.coroutines.*
import kotlin.coroutines.CoroutineContext

// UniFFI-generated Kotlin bindings (produced by CI via `uniffi-bindgen generate`).
// Expected class: rust_archive_core.ArchiveEngine  (package rust_archive_core)
import rust_archive_core.ArchiveEngine
import rust_archive_core.ArchiveEntryInfo
import rust_archive_core.ArchiveInfoResult
import rust_archive_core.ChecksumResult
import rust_archive_core.ArchiveError

data class UiState(
    val entries: List<ArchiveEntryInfo> = emptyList(),
    val info: ArchiveInfoResult? = null,
    val loading: Boolean = false,
    val error: String? = null,
    val progress: Float = 0f,
    val speedMbps: Double = 0.0,
    val etaSeconds: Long = 0,
)

sealed class JobEvent {
    object Started : JobEvent()
    data class Progress(val fraction: Float, val speedMbps: Double, val etaSeconds: Long) : JobEvent()
    object Completed : JobEvent()
    data class Failed(val message: String) : JobEvent()
}

class ArchiveViewModel(application: Application) : AndroidViewModel(application) {
    private val engine = ArchiveEngine.new()

    private val _uiState = MutableLiveData(UiState())
    val uiState: LiveData<UiState> = _uiState

    private val _jobEvent = MutableLiveData<JobEvent?>(null)
    val jobEvent: LiveData<JobEvent?> = _jobEvent

    private var lastProgressEmit = 0L
    private val progressMinIntervalMs = 100 // throttle to 10 updates/sec

    /** Current working path (folder or archive being browsed). */
    private var currentPath: String = ""

    fun browse(path: String) {
        viewModelScope.launch {
            currentPath = path
            _uiState.value = _uiState.value?.copy(loading = true, error = null)
            try {
                val entries = withContext(Dispatchers.IO) {
                    engine.listEntries(path, null)
                }
                _uiState.value = _uiState.value?.copy(entries = entries, loading = false)
            } catch (e: ArchiveError) {
                _uiState.value = _uiState.value?.copy(loading = false, error = e.message)
            } catch (e: Exception) {
                _uiState.value = _uiState.value?.copy(loading = false, error = e.message)
            }
        }
    }

    fun refreshInfo(path: String) {
        viewModelScope.launch {
            try {
                val info = withContext(Dispatchers.IO) { engine.getArchiveInfo(path, null) }
                _uiState.value = _uiState.value?.copy(info = info)
            } catch (e: ArchiveError) {
                _uiState.value = _uiState.value?.copy(error = e.message)
            }
        }
    }

    fun extractAll(archive: String, outputDir: String, password: String?) {
        runJob("extract") {
            engine.extractAll(archive, outputDir, password)
        }
    }

    fun createArchive(archive: String, inputs: List<String>, format: String, level: Int, password: String?, splitMb: Long) {
        runJob("create") {
            val splitBytes = splitMb * 1024 * 1024
            engine.createArchive(archive, inputs, format, level.coerceAtMost(9).toUInt(), password, splitBytes)
        }
    }

    fun testArchive(archive: String, password: String?) {
        runJob("test") {
            engine.testArchive(archive, password)
        }
    }

    fun checksums(file: String): LiveData<ChecksumResult?> {
        val result = MutableLiveData<ChecksumResult?>(null)
        viewModelScope.launch {
            try {
                val c = withContext(Dispatchers.IO) { engine.calculateChecksums(file) }
                result.value = c
            } catch (e: ArchiveError) {
                _uiState.value = _uiState.value?.copy(error = e.message)
            }
        }
        return result
    }

    fun cancel() {
        engine.cancel()
    }

    private fun runJob(label: String, block: suspend CoroutineScope.() -> Unit) {
        viewModelScope.launch {
            val start = System.currentTimeMillis()
            var lastBytes = 0L
            _jobEvent.value = JobEvent.Started
            _uiState.value = _uiState.value?.copy(loading = true, error = null, progress = 0f)
            try {
                withContext(Dispatchers.IO) {
                    // Note: UniFFI ArchiveEngine methods are blocking; the real progress
                    // throttling is implemented inside the Rust engine (callbacks capped at 10/s).
                    block(this)
                }
                val elapsed = (System.currentTimeMillis() - start) / 1000.0
                _jobEvent.value = JobEvent.Completed
                _uiState.value = _uiState.value?.copy(loading = false, progress = 1f)
            } catch (e: ArchiveError) {
                _jobEvent.value = JobEvent.Failed(e.message ?: "Operation failed")
                _uiState.value = _uiState.value?.copy(loading = false, error = e.message)
            } catch (e: Exception) {
                _jobEvent.value = JobEvent.Failed(e.message)
                _uiState.value = _uiState.value?.copy(loading = false, error = e.message)
            }
        }
    }

    /** Throttle progress callbacks so the UI never stutters (max 10 updates/sec). */
    fun maybeEmitProgress(bytesDone: Long, totalBytes: Long, startTime: Long) {
        val now = System.currentTimeMillis()
        if (now - lastProgressEmit < progressMinIntervalMs) return
        lastProgressEmit = now
        val elapsedSec = (now - startTime) / 1000.0
        val speed = if (elapsedSec > 0) bytesDone / 1024.0 / 1024.0 / elapsedSec else 0.0
        val fraction = if (totalBytes > 0) (bytesDone.toDouble() / totalBytes).coerceIn(0.0, 1.0) else 0f
        val eta = if (speed > 0 && totalBytes > bytesDone) ((totalBytes - bytesDone) / 1024.0 / 1024.0 / speed).toLong() else 0L
        _jobEvent.value = JobEvent.Progress(fraction, speed, eta)
        _uiState.value = _uiState.value?.copy(progress = fraction, speedMbps = speed, etaSeconds = eta)
    }

    fun getUriPath(uri: Uri): String {
        return uri.path ?: uri.toString()
    }
}
