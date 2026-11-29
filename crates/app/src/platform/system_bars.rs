//! Android's status and navigation bars take the theme's background, with
//! icons that read on it, through `app.steps.SystemBars` (android/). With
//! True black the whole OLED screen stays dark. Nothing on the Mac.
// Adapted from batna-app main: crates/app/src/platform/mod.rs (system_bars).

/// `day` and `night` are `#rrggbb`: the same for a fixed theme.
pub fn apply(day: &str, night: &str) {
    #[cfg(target_os = "android")]
    {
        if let Err(e) = android::apply(argb(day), argb(night)) {
            crate::diag::report!("System bars: {e}");
        }
    }
    #[cfg(not(target_os = "android"))]
    let _ = (day, night);
}

/// `#rrggbb` as the opaque ARGB int Android's `Window` takes; anything
/// that doesn't parse is black.
#[cfg_attr(not(any(target_os = "android", test)), allow(dead_code))]
pub(crate) fn argb(hex: &str) -> i32 {
    let rgb = u32::from_str_radix(hex.trim_start_matches('#'), 16).unwrap_or(0);
    (0xff00_0000 | rgb) as i32
}

/// Whether the device is in dark mode, where the platform can tell
/// (Android); `None` elsewhere, where `prefers-color-scheme` is right.
pub fn device_dark() -> Option<bool> {
    #[cfg(target_os = "android")]
    {
        android::is_night().map_err(|e| crate::diag::report!("Night mode: {e}")).ok()
    }
    #[cfg(not(target_os = "android"))]
    None
}

/// Focus mode on Android: the status and navigation bars hide while the
/// calling component (the focus button of an open lesson or study screen)
/// is mounted and focus is on; a swipe from the edge shows them for a
/// moment. They come back when focus goes off or the task closes. Nothing
/// on the Mac or the web, where hiding the app's own chrome is the whole
/// of focus.
pub fn use_immersive(on: bool) {
    use dioxus::prelude::*;
    use_effect(use_reactive!(|on| immersive(on)));
    use_drop(|| immersive(false));
}

fn immersive(on: bool) {
    #[cfg(target_os = "android")]
    if let Err(e) = android::immersive(on) {
        crate::diag::report!("Focus bars: {e}");
    }
    #[cfg(not(target_os = "android"))]
    let _ = on;
}

#[cfg(target_os = "android")]
mod android {
    use jni::objects::JClassLoader;
    use jni::refs::LoaderContext;
    use jni::{JValue, jni_sig, jni_str};

    use crate::platform::tts_android::with_activity;

    /// `SystemBars.apply(activity, day, night)`, colours as ARGB ints.
    pub fn apply(day: i32, night: i32) -> Result<(), String> {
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
                LoaderContext::Loader(&loader).load_class(env, jni_str!("app.steps.SystemBars"), true)?;
            env.call_static_method(
                &class,
                jni_str!("apply"),
                jni_sig!("(Landroid/app/Activity;II)V"),
                &[JValue::Object(activity), JValue::Int(day), JValue::Int(night)],
            )
            .map(drop)
        })
    }

    /// `SystemBars.isNight(activity)`.
    pub fn is_night() -> Result<bool, String> {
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
                LoaderContext::Loader(&loader).load_class(env, jni_str!("app.steps.SystemBars"), true)?;
            env.call_static_method(
                &class,
                jni_str!("isNight"),
                jni_sig!("(Landroid/app/Activity;)Z"),
                &[JValue::Object(activity)],
            )?
            .z()
        })
    }

    /// `SystemBars.immersive(activity, on)`.
    pub fn immersive(on: bool) -> Result<(), String> {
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
                LoaderContext::Loader(&loader).load_class(env, jni_str!("app.steps.SystemBars"), true)?;
            env.call_static_method(
                &class,
                jni_str!("immersive"),
                jni_sig!("(Landroid/app/Activity;Z)V"),
                &[JValue::Object(activity), JValue::Bool(on)],
            )
            .map(drop)
        })
    }
}
