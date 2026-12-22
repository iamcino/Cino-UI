//! Touch feedback for the kit's `Haptics` global (`ui/haptics.slint`).
//!
//! ```ignore
//! ui.global::<Haptics>().on_play(cino_ui::haptics::play);
//! ```
//!
//! Vibrates on Android with the crate feature `android` and the
//! `android.permission.VIBRATE` permission in the manifest; does nothing
//! anywhere else. Android's own "touch feedback" setting still applies.

/// What a `kind` from the `Haptics` global means.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haptic {
    /// A threshold passed or a value changed.
    Tick,
    /// A long press was recognised.
    LongPress,
    Success,
    Warning,
}

impl Haptic {
    /// Unknown numbers give `None`, so a newer kit stays silent, not wrong.
    pub fn from_kind(kind: i32) -> Option<Self> {
        Some(match kind {
            0 => Self::Tick,
            1 => Self::LongPress,
            2 => Self::Success,
            3 => Self::Warning,
            _ => return None,
        })
    }

    /// `VibrationEffect.EFFECT_*` for `createPredefined` (Android 10+).
    pub fn android_effect(self) -> i32 {
        match self {
            Self::Tick => 2,      // EFFECT_TICK
            Self::LongPress => 5, // EFFECT_HEAVY_CLICK
            Self::Success => 0,   // EFFECT_CLICK
            Self::Warning => 1,   // EFFECT_DOUBLE_CLICK
        }
    }

    /// Length in ms for Android 8 and 9, which have no predefined effects.
    pub fn millis(self) -> i64 {
        match self {
            Self::Tick => 8,
            Self::LongPress => 25,
            Self::Success => 15,
            Self::Warning => 40,
        }
    }
}

/// Plays one effect; pass it to `Haptics.on_play`. Failures (no motor, no
/// permission) are ignored: feedback is never worth an error.
pub fn play(kind: i32) {
    if let Some(haptic) = Haptic::from_kind(kind) {
        #[cfg(all(target_os = "android", feature = "android"))]
        android::vibrate(haptic);
        #[cfg(not(all(target_os = "android", feature = "android")))]
        let _ = haptic;
    }
}

#[cfg(all(target_os = "android", feature = "android"))]
mod android {
    use super::Haptic;
    use jni::objects::{JObject, JValue};
    use jni::{jni_sig, jni_str, Env, JavaVM};

    pub fn vibrate(haptic: Haptic) {
        // Set by Slint's Android backend before any window exists.
        let Ok(vm) = JavaVM::singleton() else { return };
        let _ = vm.attach_current_thread(|env| {
            let done = play(env, haptic);
            if done.is_err() && env.exception_check() {
                env.exception_clear();
            }
            done
        });
    }

    fn play(env: &mut Env, haptic: Haptic) -> jni::errors::Result<()> {
        // SAFETY: android-activity stores a global reference to the
        // application here, valid for the life of the process.
        // Borrowed, because it is not a local reference of ours to own.
        let context = ndk_context::android_context().context().cast();
        let context = unsafe { env.as_cast_raw::<JObject>(&context)? };
        let name = env.new_string("vibrator")?;
        let vibrator = env
            .call_method(
                &context,
                jni_str!("getSystemService"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
                &[JValue::Object(&name)],
            )?
            .l()?;
        if vibrator.is_null() {
            return Ok(());
        }
        let sdk = env
            .get_static_field(jni_str!("android/os/Build$VERSION"), jni_str!("SDK_INT"), jni_sig!("I"))?
            .i()?;
        let effect = jni_str!("android/os/VibrationEffect");
        let effect = if sdk >= 29 {
            env.call_static_method(
                effect,
                jni_str!("createPredefined"),
                jni_sig!("(I)Landroid/os/VibrationEffect;"),
                &[JValue::Int(haptic.android_effect())],
            )?
        } else {
            // -1: VibrationEffect.DEFAULT_AMPLITUDE.
            env.call_static_method(
                effect,
                jni_str!("createOneShot"),
                jni_sig!("(JI)Landroid/os/VibrationEffect;"),
                &[JValue::Long(haptic.millis()), JValue::Int(-1)],
            )?
        }
        .l()?;
        // Usage 13 (USAGE_ASSISTANCE_SONIFICATION) marks it as touch
        // feedback, so the person's system setting can turn it off.
        let builder = env.new_object(jni_str!("android/media/AudioAttributes$Builder"), jni_sig!("()V"), &[])?;
        let builder = env
            .call_method(
                &builder,
                jni_str!("setUsage"),
                jni_sig!("(I)Landroid/media/AudioAttributes$Builder;"),
                &[JValue::Int(13)],
            )?
            .l()?;
        let attributes = env
            .call_method(&builder, jni_str!("build"), jni_sig!("()Landroid/media/AudioAttributes;"), &[])?
            .l()?;
        env.call_method(
            &vibrator,
            jni_str!("vibrate"),
            jni_sig!("(Landroid/os/VibrationEffect;Landroid/media/AudioAttributes;)V"),
            &[JValue::Object(&effect), JValue::Object(&attributes)],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_match_the_slint_global() {
        assert_eq!(Haptic::from_kind(0), Some(Haptic::Tick));
        assert_eq!(Haptic::from_kind(3), Some(Haptic::Warning));
        assert_eq!(Haptic::from_kind(4), None);
        assert_eq!(Haptic::from_kind(-1), None);
        let effects = [0, 1, 2, 3].map(|k| Haptic::from_kind(k).unwrap().android_effect());
        assert_eq!(effects, [2, 5, 0, 1]);
        // Off Android it is a no-op, for any number.
        play(0);
        play(99);
    }
}
