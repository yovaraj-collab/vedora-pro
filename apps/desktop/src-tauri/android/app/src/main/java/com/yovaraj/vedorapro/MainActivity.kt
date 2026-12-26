package com.yovaraj.vedorapro

import android.graphics.Color
import android.os.Bundle
import android.system.Os
import android.view.View
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.SystemBarStyle
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat

class MainActivity : TauriActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        // The engine writes temporary files; Android's default temp folder is not writable.
        Os.setenv("TMPDIR", cacheDir.absolutePath, true)
        val bars = SystemBarStyle.dark(Color.TRANSPARENT)
        enableEdgeToEdge(bars, bars)
        super.onCreate(savedInstanceState)

        // Keep the app clear of the status bar, navigation bar, camera cut-out and keyboard.
        val content = findViewById<View>(android.R.id.content)
        ViewCompat.setOnApplyWindowInsetsListener(content) { view, insets ->
            val edges = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or
                    WindowInsetsCompat.Type.displayCutout() or
                    WindowInsetsCompat.Type.ime()
            )
            view.setPadding(edges.left, edges.top, edges.right, edges.bottom)
            WindowInsetsCompat.CONSUMED
        }
    }

    /** Back closes whatever is open in the app first, then leaves without closing documents. */
    override fun onWebViewCreate(webView: WebView) {
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                webView.evaluateJavascript(BACK_SCRIPT) { handled ->
                    if (handled != "true") moveTaskToBack(true)
                }
            }
        })
    }

    private companion object {
        const val BACK_SCRIPT =
            "!document.dispatchEvent(new CustomEvent('vedora-back', { cancelable: true }))"
    }
}
