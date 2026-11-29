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
 * is opened in a WebView, and the redirect it answers with is delivered to the activity as a VIEW intent. Core's
 * scripted instance redirects only to loopback addresses, so the test signs in with [REDIRECT] (the app's own
 * redirect is its id as a scheme, which the scripted instance refuses).
 */
object RedirectBrowser {
    /** The loopback redirect core's scripted instance accepts; nothing listens on it. */
    const val REDIRECT = "http://127.0.0.1:47123/callback"

    private var view: WebView? = null
    private var delivered = false

    @SuppressLint("SetJavaScriptEnabled")
    fun open(url: String) {
        val instrumentation = InstrumentationRegistry.getInstrumentation()
        val context = instrumentation.targetContext
        // Why: the library may call the browser from its worker thread or from the main thread.
        android.os.Handler(android.os.Looper.getMainLooper()).post {
            view = WebView(context).apply {
                webViewClient = object : WebViewClient() {
                    override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean =
                        deliver(request.url)

                    override fun onPageStarted(view: WebView, url: String, favicon: android.graphics.Bitmap?) {
                        TestInstance.log("browser: loading $url")
                        deliver(Uri.parse(url))
                    }

                    override fun onReceivedError(
                        view: WebView,
                        request: WebResourceRequest,
                        error: android.webkit.WebResourceError
                    ) {
                        TestInstance.log("browser: ${request.url} failed: ${error.description}")
                        deliver(request.url)
                    }

                    private fun deliver(target: Uri): Boolean {
                        val ours = target.toString().startsWith(REDIRECT)
                        if (!ours || delivered) return ours
                        delivered = true
                        TestInstance.log("browser: redirect $target")
                        context.startActivity(
                            Intent(Intent.ACTION_VIEW, target)
                                .setClass(context, MainActivity::class.java)
                                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                        )
                        return true
                    }
                }
                TestInstance.log("browser: open $url")
                loadUrl(url)
            }
        }
    }
}
