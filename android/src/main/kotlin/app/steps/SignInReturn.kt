package app.steps

import android.app.Activity
import android.app.ActivityManager
import android.os.Bundle

/**
 * "ارجع لـ Steps" on the Google sign-in page in Chrome (app.steps://signed-in).
 * Invisible: it brings the running Steps to the front and finishes. Android
 * keeps a backgrounded app off the network, so the sign-in Google just
 * approved finishes once Steps is back in front (crates/app/src/cloud/engine.rs).
 * The link carries nothing: the code already reached the app's loopback listener.
 */
class SignInReturnActivity : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        // Never a second Steps screen: see StepsFront.
        StepsFront.bring(this)
        finish()
    }
}

/**
 * Whether Steps is in front (crates/app/src/cloud/mod.rs, `in_foreground`).
 * Google's sign-in code is single-use, and Android may cut a backgrounded
 * app's sockets mid-request (ECONNABORTED) after Google has already taken the
 * code, so the exchange waits until Steps is in front.
 */
object SignInBridge {
    @JvmStatic
    fun inForeground(): Boolean {
        val info = ActivityManager.RunningAppProcessInfo()
        ActivityManager.getMyMemoryState(info)
        return info.importance <= ActivityManager.RunningAppProcessInfo.IMPORTANCE_FOREGROUND
    }
}
