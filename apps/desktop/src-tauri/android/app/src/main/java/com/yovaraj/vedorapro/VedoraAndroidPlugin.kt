package com.yovaraj.vedorapro

import android.app.Activity
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.os.CancellationSignal
import android.os.Environment
import android.os.ParcelFileDescriptor
import android.print.PageRange
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import android.print.PrintDocumentInfo
import android.print.PrintManager
import android.provider.MediaStore
import android.provider.OpenableColumns
import android.webkit.MimeTypeMap
import android.webkit.WebView
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.io.IOException
import java.security.MessageDigest
import java.util.UUID
import kotlin.concurrent.thread

@InvokeArg
class UriArgs {
    lateinit var uri: String
    var name: String = "document.pdf"
}

@InvokeArg
class PathArgs {
    lateinit var path: String
    var name: String = "document.pdf"
}

@InvokeArg
class UrlArgs {
    lateinit var url: String
}

/**
 * Connects Android documents (content:// URIs) to the file-based PDF engine.
 *
 * Every private copy sits next to a small ".source" file holding the URI it came from,
 * so saving still reaches the user's document after the app has been restarted.
 */
@TauriPlugin
class VedoraAndroidPlugin(private val activity: Activity) : Plugin(activity) {
    private val launchUris = mutableListOf<Uri>()
    private val documentsRoot get() = File(activity.filesDir, "documents")
    private val exportsRoot get() = File(activity.cacheDir, "exports")

    override fun load(webView: WebView) {
        exportsRoot.deleteRecursively()
        pruneDocuments()
        collect(activity.intent)
    }

    override fun onNewIntent(intent: Intent) = collect(intent)

    private fun collect(intent: Intent?) {
        val uri = when (intent?.action) {
            Intent.ACTION_VIEW, Intent.ACTION_EDIT -> intent.data
            Intent.ACTION_SEND -> {
                @Suppress("DEPRECATION")
                intent.getParcelableExtra(Intent.EXTRA_STREAM) as? Uri
            }
            else -> null
        } ?: return
        if (uri.scheme == "content") synchronized(launchUris) { launchUris.add(uri) }
        // The activity keeps its intent; do not open the same file again after a rotation.
        intent?.action = Intent.ACTION_MAIN
    }

    @Command
    fun takeLaunchFiles(invoke: Invoke) = background(invoke) {
        val uris = synchronized(launchUris) { launchUris.toList().also { launchUris.clear() } }
        invoke.resolveObject(uris.mapNotNull { runCatching { importUri(it) }.getOrNull() })
    }

    @Command
    fun importFile(invoke: Invoke) {
        val uri = Uri.parse(invoke.parseArgs(UriArgs::class.java).uri)
        background(invoke) {
            if (uri.scheme != "content") throw IOException("Unsupported Android document")
            invoke.resolveObject(importUri(uri))
        }
    }

    /** Private file for a document the user just created with the system save dialog. */
    @Command
    fun prepareOutput(invoke: Invoke) {
        val args = invoke.parseArgs(UriArgs::class.java)
        background(invoke) {
            val uri = Uri.parse(args.uri)
            keepAccess(uri)
            val target = privateFile(uri, args.name)
            target.delete()
            invoke.resolveObject(target.absolutePath)
        }
    }

    @Command
    fun prepareOutputDir(invoke: Invoke) = background(invoke) {
        val dir = File(exportsRoot, UUID.randomUUID().toString())
        if (!dir.mkdirs()) throw IOException("Could not create the export folder")
        invoke.resolveObject(dir.absolutePath)
    }

    /** Write a private file back to its document, or move an export folder to Downloads. */
    @Command
    fun syncFile(invoke: Invoke) {
        val path = File(invoke.parseArgs(PathArgs::class.java).path)
        background(invoke) {
            if (path.isDirectory && path.parentFile == exportsRoot) {
                path.walkTopDown().filter { it.isFile }.forEach { toDownloads(it) }
                path.deleteRecursively()
            } else {
                val source = sourceFile(path)
                if (source.isFile && path.isFile) writeBack(path, Uri.parse(source.readText()))
            }
            invoke.resolve(JSObject())
        }
    }

    @Command
    fun openUrl(invoke: Invoke) {
        val uri = Uri.parse(invoke.parseArgs(UrlArgs::class.java).url)
        if (uri.scheme != "https") {
            invoke.reject("Only https links can be opened")
            return
        }
        try {
            activity.startActivity(Intent(Intent.ACTION_VIEW, uri))
            invoke.resolve(JSObject())
        } catch (error: Exception) {
            invoke.reject("No app on this device can open the link")
        }
    }

    @Command
    fun printPdf(invoke: Invoke) {
        val args = invoke.parseArgs(PathArgs::class.java)
        activity.runOnUiThread {
            try {
                val manager = activity.getSystemService(Context.PRINT_SERVICE) as PrintManager
                manager.print(args.name, PdfPrintAdapter(File(args.path), args.name), null)
                invoke.resolve(JSObject())
            } catch (error: Exception) {
                invoke.reject(error.message ?: "Could not open the print screen")
            }
        }
    }

    private fun background(invoke: Invoke, work: () -> Unit) {
        thread {
            try {
                work()
            } catch (error: Exception) {
                invoke.reject(error.message ?: "Could not access the document")
            }
        }
    }

    private fun importUri(uri: Uri): String {
        keepAccess(uri)
        val target = privateFile(uri, displayName(uri))
        val input = activity.contentResolver.openInputStream(uri)
            ?: throw IOException("Android could not open the selected document")
        input.use { source -> target.outputStream().use { source.copyTo(it) } }
        if (target.length() == 0L) {
            target.delete()
            throw IOException("The selected document is empty or unreadable")
        }
        return target.absolutePath
    }

    private fun displayName(uri: Uri): String =
        activity.contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)
            ?.use { if (it.moveToFirst()) it.getString(0) else null }
            ?: "document.pdf"

    /** The same document always maps to the same private file, so "Recent" has no duplicates. */
    private fun privateFile(uri: Uri, name: String): File {
        val digest = MessageDigest.getInstance("SHA-256").digest(uri.toString().toByteArray())
        val id = digest.take(12).joinToString("") { "%02x".format(it) }
        val dir = File(documentsRoot, id)
        if (!dir.isDirectory && !dir.mkdirs()) {
            throw IOException("Could not create the private document folder")
        }
        val safeName = name.replace(Regex("[/\\\\\\u0000-\\u001f]"), "_").trim('.', ' ')
            .takeLast(120).ifBlank { "document.pdf" }
        val file = File(dir, safeName)
        sourceFile(file).writeText(uri.toString())
        return file
    }

    private fun sourceFile(file: File) = File(file.parentFile, ".source")

    private fun keepAccess(uri: Uri) {
        val flags = Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION
        val resolver = activity.contentResolver
        runCatching { resolver.takePersistableUriPermission(uri, flags) }.onFailure {
            runCatching {
                resolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }
        }
    }

    private fun writeBack(file: File, uri: Uri) {
        try {
            val output = activity.contentResolver.openOutputStream(uri, "wt")
                ?: throw IOException("no stream")
            output.use { sink -> file.inputStream().use { it.copyTo(sink) } }
        } catch (error: Exception) {
            throw IOException("The original file is read-only. Use Save As to keep your changes.")
        }
    }

    private fun toDownloads(file: File) {
        val resolver = activity.contentResolver
        val mime = MimeTypeMap.getSingleton()
            .getMimeTypeFromExtension(file.extension.lowercase()) ?: "application/octet-stream"
        val values = ContentValues().apply {
            put(MediaStore.Downloads.DISPLAY_NAME, file.name)
            put(MediaStore.Downloads.MIME_TYPE, mime)
            put(
                MediaStore.Downloads.RELATIVE_PATH,
                "${Environment.DIRECTORY_DOWNLOADS}/Vedora Pro"
            )
        }
        val uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values)
            ?: throw IOException("Could not write to Downloads")
        resolver.openOutputStream(uri)?.use { sink -> file.inputStream().use { it.copyTo(sink) } }
            ?: throw IOException("Could not write to Downloads")
    }

    /** Private copies are only needed while a file is in "Recent"; keep the newest 60. */
    private fun pruneDocuments() {
        documentsRoot.listFiles()?.sortedByDescending { dir ->
            dir.listFiles()?.maxOfOrNull { it.lastModified() } ?: 0L
        }?.drop(60)?.forEach { it.deleteRecursively() }
    }
}

private class PdfPrintAdapter(private val file: File, private val name: String) :
    PrintDocumentAdapter() {
    override fun onLayout(
        oldAttributes: PrintAttributes?,
        newAttributes: PrintAttributes?,
        cancellationSignal: CancellationSignal?,
        callback: LayoutResultCallback,
        extras: Bundle?
    ) {
        if (cancellationSignal?.isCanceled == true) {
            callback.onLayoutCancelled()
            return
        }
        val info = PrintDocumentInfo.Builder(name)
            .setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT)
            .build()
        callback.onLayoutFinished(info, oldAttributes != newAttributes)
    }

    override fun onWrite(
        pages: Array<out PageRange>?,
        destination: ParcelFileDescriptor,
        cancellationSignal: CancellationSignal?,
        callback: WriteResultCallback
    ) {
        try {
            file.inputStream().use { source ->
                ParcelFileDescriptor.AutoCloseOutputStream(destination).use { source.copyTo(it) }
            }
            callback.onWriteFinished(arrayOf(PageRange.ALL_PAGES))
        } catch (error: Exception) {
            callback.onWriteFailed(error.message)
        }
    }
}
