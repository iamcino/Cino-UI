# cino-ui-mobile

A phone and tablet app on cino-ui (0.14.2): `MobileShell` with a bottom tab
bar on phones, a rail on foldables (600px) and an open rail on tablets
(840px), large titles that fold as the page scrolls, a floating toolbar
for a picked row, a FAB and a bottom sheet. `Theme.touch` is on (44px
controls), the window's safe area pads the bars, and the first start
follows the system's light or dark mode and shows the introduction.

It also shows Android's Back (`BackScope`), a file page that slides in on
phones and docks from 600px, swipe rows with Undo, long press, pull to
refresh, full-screen search, a mini bar for the running download, date and
time pickers, the on-screen keyboard space and touch feedback (the VIBRATE
permission in `Cargo.toml`).

## Desktop preview

The folder is its own Cargo workspace (cargo-apk cannot build a member of
a workspace whose root is also a package), so run it from here:

```
cd examples/mobile
cargo run
```

Resize the window to see the tab bar, the rail and the open rail.

## Android

The library is the Android entry point (`android_main`, NativeActivity).
Build it with [cargo-apk](https://crates.io/crates/cargo-apk), the Android
SDK (platform 35, build tools) and the NDK:

```
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk
export ANDROID_HOME=... ANDROID_NDK_ROOT=...
cargo apk build --lib --release
```

A release build needs a key: set `CARGO_APK_RELEASE_KEYSTORE` and
`CARGO_APK_RELEASE_KEYSTORE_PASSWORD`, or use `cargo apk run --lib` for a debug build on a connected phone. CI builds the
APK on every change to the kit or this folder (`.github/workflows/android.yml`,
artifact `cino-ui-mobile-apk`), signed with a throwaway key.

Rendering is femtovg on OpenGL ES, so no Skia download is needed. Min SDK
26 (Android 8).

## Screens

`cargo run --features render -- --render shots` draws
every screen at phone (390 x 844) and tablet size in light/dark x vi/en.
