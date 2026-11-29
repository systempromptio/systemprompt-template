package io.systemprompt.mobile

import android.annotation.SuppressLint
import android.content.Intent
import android.net.Uri
import android.webkit.WebResourceRequest
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.test.platform.app.InstrumentationRegistry

/**
 * A browser for the tests: the emulator image has none to host a Custom Tab, so the instance's authorise page
 * is opened in a WebView, and the redirect it answers with is delivered to the app's intent filter as a
 * browser would deliver it. The app then hands it to the shared library as it does in production.
 */
object RedirectBrowser {
    private var view: WebView? = null

    @SuppressLint("SetJavaScriptEnabled")
    fun open(url: String) {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val context = instrumentation.targetContext
        instrumentation.runOnMainSync {
            view = WebView(context).apply {
                webViewClient = object : WebViewClient() {
                    override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                        val target: Uri = request.url
                        if (target.scheme != context.packageName) return false
                        context.startActivity(
                            Intent(Intent.ACTION_VIEW, target)
                                .setPackage(context.packageName)
                                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                        )
                        return true
                    }
                }
                loadUrl(url)
            }
        }
    }
}
