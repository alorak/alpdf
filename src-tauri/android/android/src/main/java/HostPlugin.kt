package com.alorak.alpdf.host

import android.app.Activity
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.net.Uri
import android.os.Bundle
import android.os.CancellationSignal
import android.os.ParcelFileDescriptor
import android.print.PageRange
import android.print.PrintAttributes
import android.print.PrintDocumentAdapter
import android.print.PrintDocumentInfo
import android.print.PrintManager
import android.provider.OpenableColumns
import android.view.View
import android.webkit.WebView
import androidx.appcompat.app.AppCompatActivity
import androidx.core.content.IntentCompat
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import app.tauri.annotation.Command
import app.tauri.annotation.InvokeArg
import app.tauri.annotation.TauriPlugin
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import app.tauri.plugin.Plugin
import java.io.File
import java.io.IOException
import kotlin.concurrent.thread

private const val STATE_KEY = "alpdf"

@InvokeArg
class DescribeArgs {
    lateinit var uri: String
}

@InvokeArg
class DeliverArgs {
    lateinit var path: String
    lateinit var uri: String
}

@InvokeArg
class PrintArgs {
    lateinit var path: String
    lateinit var name: String
}

@InvokeArg
class AppearanceArgs {
    var dark: Boolean = false
    lateinit var color: String
}

@InvokeArg
class ImmersiveArgs {
    var on: Boolean = false
}

@TauriPlugin
class HostPlugin(private val activity: Activity) : Plugin(activity) {
    private val content: View get() = activity.findViewById(android.R.id.content)
    private val bars get() = WindowCompat.getInsetsController(activity.window, content)

    /**
     * Android starts an app it has ended with the intent of its first start. The
     * files in it were opened back then and must not cover what is read now.
     */
    private val alreadyOpened = mutableSetOf<Uri>()

    init {
        val state = (activity as AppCompatActivity).savedStateRegistry
        val restored = state.consumeRestoredStateForKey(STATE_KEY) != null
        val fromHistory = activity.intent.flags and Intent.FLAG_ACTIVITY_LAUNCHED_FROM_HISTORY != 0
        if (restored || fromHistory) alreadyOpened += filesIn(activity.intent)
        state.registerSavedStateProvider(STATE_KEY) {
            Bundle().apply { putBoolean("started", true) }
        }
    }

    private fun filesIn(intent: Intent): Set<Uri> {
        val clip = intent.clipData
        return setOfNotNull(
            intent.data,
            IntentCompat.getParcelableExtra(intent, Intent.EXTRA_STREAM, Uri::class.java)
        ) + (0 until (clip?.itemCount ?: 0)).mapNotNull { clip?.getItemAt(it)?.uri }
    }

    /** The page starts below the status bar and ends above the keyboard. */
    override fun load(webView: WebView) {
        activity.runOnUiThread {
            ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
                val used = insets.getInsets(
                    WindowInsetsCompat.Type.systemBars()
                        or WindowInsetsCompat.Type.displayCutout()
                        or WindowInsetsCompat.Type.ime()
                )
                view.setPadding(used.left, used.top, used.right, used.bottom)
                WindowInsetsCompat.CONSUMED
            }
            ViewCompat.requestApplyInsets(content)
        }
    }

    @Command
    fun describe(invoke: Invoke) {
        val uri = Uri.parse(invoke.parseArgs(DescribeArgs::class.java).uri)
        val resolver = activity.contentResolver
        val result = JSObject()
        // Once only: the user may open the same file again.
        result.put("alreadyOpened", alreadyOpened.remove(uri))
        try {
            result.put("mime", resolver.getType(uri))
            resolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
                if (it.moveToFirst() && !it.isNull(0)) result.put("name", it.getString(0))
            }
            invoke.resolve(result)
        } catch (error: Exception) {
            invoke.reject(error.message ?: "The file could not be described")
        }
    }

    /**
     * Rust could write to the address too, but only with a descriptor that Android
     * has let go of. Other apps then see the file with the size it had before: 0 B.
     */
    @Command
    fun deliver(invoke: Invoke) {
        val args = invoke.parseArgs(DeliverArgs::class.java)
        thread {
            try {
                val output = activity.contentResolver.openOutputStream(Uri.parse(args.uri), "wt")
                    ?: throw IOException("The chosen place cannot be written to")
                output.use { File(args.path).inputStream().use { input -> input.copyTo(it) } }
                invoke.resolve()
            } catch (error: Exception) {
                invoke.reject(error.message ?: "The chosen place cannot be written to")
            }
        }
    }

    @Command
    fun print(invoke: Invoke) {
        val args = invoke.parseArgs(PrintArgs::class.java)
        activity.runOnUiThread {
            try {
                val manager = activity.getSystemService(Context.PRINT_SERVICE) as PrintManager
                manager.print(args.name, PdfPrintAdapter(File(args.path), args.name), null)
                invoke.resolve()
            } catch (error: Exception) {
                invoke.reject(error.message ?: "Printing is not available")
            }
        }
    }

    @Command
    fun setAppearance(invoke: Invoke) {
        val args = invoke.parseArgs(AppearanceArgs::class.java)
        activity.runOnUiThread {
            try {
                content.setBackgroundColor(Color.parseColor(args.color))
                bars.isAppearanceLightStatusBars = !args.dark
                bars.isAppearanceLightNavigationBars = !args.dark
                invoke.resolve()
            } catch (error: Exception) {
                invoke.reject(error.message ?: "Unknown color")
            }
        }
    }

    @Command
    fun setImmersive(invoke: Invoke) {
        val args = invoke.parseArgs(ImmersiveArgs::class.java)
        activity.runOnUiThread {
            bars.systemBarsBehavior =
                WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            if (args.on) bars.hide(WindowInsetsCompat.Type.systemBars())
            else bars.show(WindowInsetsCompat.Type.systemBars())
            invoke.resolve()
        }
    }
}

/** Hands the finished PDF to the system's print screen as it is. */
private class PdfPrintAdapter(private val file: File, private val name: String) :
    PrintDocumentAdapter() {
    override fun onLayout(
        old: PrintAttributes?,
        new: PrintAttributes,
        cancel: CancellationSignal,
        callback: LayoutResultCallback,
        extras: Bundle?
    ) {
        if (cancel.isCanceled) return callback.onLayoutCancelled()
        val info = PrintDocumentInfo.Builder(name)
            .setContentType(PrintDocumentInfo.CONTENT_TYPE_DOCUMENT)
            .build()
        callback.onLayoutFinished(info, old == null)
    }

    override fun onWrite(
        pages: Array<out PageRange>,
        output: ParcelFileDescriptor,
        cancel: CancellationSignal,
        callback: WriteResultCallback
    ) {
        thread {
            try {
                file.inputStream().use { input ->
                    ParcelFileDescriptor.AutoCloseOutputStream(output).use { input.copyTo(it) }
                }
                if (cancel.isCanceled) callback.onWriteCancelled()
                else callback.onWriteFinished(arrayOf(PageRange.ALL_PAGES))
            } catch (error: Exception) {
                callback.onWriteFailed(error.message)
            }
        }
    }

    override fun onFinish() {
        file.delete()
    }
}
