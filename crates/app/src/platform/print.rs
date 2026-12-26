//! Prints the exam-night sheet (`crate::examnight`), on paper or as a PDF
//! through the system print dialog's "Save as PDF".
//!
//! First the shared script (`study_ui::print_js`) copies the sheet under
//! `body`, where the print stylesheet shows only that copy; then the
//! platform's print dialog opens over the page: Android's PrintManager on
//! the app's WebView (`app.steps.PrintPage` in android/), the WebView's own
//! print on the Mac, `window.print()` on the web.
//!
//! Adapted from batna-app main: crates/app/src/platform/print.rs.

use dioxus::prelude::*;

/// Copies the sheet for printing and opens the print dialog; `title` names
/// the print job (the PDF's suggested name).
pub async fn sheet(title: &str) -> Result<(), String> {
    let web = cfg!(target_arch = "wasm32");
    let found = document::eval(&study_ui::print_js(web)).await.map_err(|e| e.to_string())?;
    if found != serde_json::Value::Bool(true) {
        return Err("no sheet on the page".into());
    }
    native(title)
}

fn native(title: &str) -> Result<(), String> {
    #[cfg(all(target_os = "android", not(test)))]
    return android::print(title);
    #[cfg(all(feature = "desktop", not(target_os = "android"), not(target_arch = "wasm32"), not(test)))]
    {
        let _ = title;
        dioxus::desktop::window().print();
        return Ok(());
    }
    #[allow(unreachable_code)]
    {
        let _ = title;
        Ok(())
    }
}

#[cfg(all(target_os = "android", not(test)))]
mod android {
    use jni::objects::JClassLoader;
    use jni::refs::LoaderContext;
    use jni::{JValue, jni_sig, jni_str};

    use crate::platform::tts_android::with_activity;

    /// `PrintPage.print(activity, title)`.
    pub fn print(title: &str) -> Result<(), String> {
        with_activity(|env, activity| {
            let loader = env
                .call_method(
                    activity,
                    jni_str!("getClassLoader"),
                    jni_sig!("()Ljava/lang/ClassLoader;"),
                    &[],
                )?
                .l()?;
            let loader = env.cast_local::<JClassLoader>(loader)?;
            let class =
                LoaderContext::Loader(&loader).load_class(env, jni_str!("app.steps.PrintPage"), true)?;
            let title = env.new_string(title)?;
            env.call_static_method(
                &class,
                jni_str!("print"),
                jni_sig!("(Landroid/app/Activity;Ljava/lang/String;)V"),
                &[JValue::Object(activity), JValue::Object(&title)],
            )
            .map(drop)
        })
    }
}
