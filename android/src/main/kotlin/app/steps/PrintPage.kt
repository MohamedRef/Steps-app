package app.steps

import android.app.Activity
import android.content.Context
import android.print.PrintAttributes
import android.print.PrintManager
import android.util.Log
import android.view.View
import android.view.ViewGroup
import android.webkit.WebView

/**
 * The exam-night sheet's print button: opens Android's print dialog on the
 * app's WebView, where "Save as PDF" makes a PDF. The page's print
 * stylesheet shows only the copy of the sheet the app placed under `body`
 * just before (study_ui::print_js), so the dialog shows the whole sheet,
 * black on white, and none of the app around it. Rust calls [print].
 *
 * Adapted from batna-app main: android/src/main/kotlin/app/batna/PrintPage.kt.
 */
object PrintPage {
    private const val TAG = "StepsPrint"

    @JvmStatic
    fun print(activity: Activity, title: String) {
        activity.runOnUiThread {
            try {
                val web = find(activity.window.decorView)
                if (web == null) {
                    Log.w(TAG, "No WebView to print")
                    return@runOnUiThread
                }
                val manager = activity.getSystemService(Context.PRINT_SERVICE) as PrintManager
                val attributes = PrintAttributes.Builder()
                    .setMediaSize(PrintAttributes.MediaSize.ISO_A4)
                    .build()
                manager.print(title, web.createPrintDocumentAdapter(title), attributes)
            } catch (e: Exception) {
                Log.w(TAG, "Print failed", e)
            }
        }
    }

    private fun find(view: View): WebView? {
        if (view is WebView) return view
        if (view is ViewGroup) {
            for (i in 0 until view.childCount) find(view.getChildAt(i))?.let { return it }
        }
        return null
    }
}
