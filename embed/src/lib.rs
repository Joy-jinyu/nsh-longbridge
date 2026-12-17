//! NSH's embedding runtime for iOS and Android with `nsh-longbridge` linked in.
//!
//! The library's components are Rust, so they are compiled into the host: a
//! package holds only the app's TSX, and its `import { Button } from
//! "nsh-longbridge"` finds the component only in a runtime that registers the
//! library. The SDK NSH builds (`NativeShell.xcframework`, `nsh.aar`)
//! registers `nsh/base` alone. This crate links NSH's platform crates and the
//! library into one runtime of the same shape, with the same Swift and Java
//! API:
//!
//! - iOS: `cargo rustc --crate-type staticlib` makes `libnsh.a` with
//!   `nsh-platform-ios`'s C ABI (`nsh_*`); the UI sets are registered when
//!   the image loads, so the app calls nothing.
//! - Android: the `cdylib` is `libnsh.so` with `nsh-platform-android`'s JNI
//!   symbols; it exports `nsh_app_ui_sets`, which the runtime looks up.
//!
//! It also exports the host profile (`nsh_lb_host_profile`, the JNI method
//! of `NshLongbridge.hostProfile()`), which NSH's Swift and Java API do not
//! give an app.

#![cfg(any(target_os = "ios", target_os = "android"))]

use std::sync::OnceLock;

use nsh_core::element::Registry;

/// The nshm left out of `attrs`: `nsh-icon-lucide`'s native module exports
/// nothing (its icons are TSX, bundled into the package that imports them),
/// so no package depends on the version a host links.
const UNREPORTED: &[&str] = &["nsh-icon-lucide"];

/// The UI sets packages can import: all of `nsh/base`, which NSH's own SDK
/// registers, and the library with the icon modules its examples use. The
/// runtime does not check for duplicate names: each set's modules must
/// differ from the others'. A host that runs the same packages on another
/// platform registers the same sets there.
fn ui_sets() -> Vec<Registry> {
    vec![
        nsh_base::registry(),
        nsh_longbridge::registry(),
        nsh_icon::registry(),
        nsh_icon_lucide::registry(),
    ]
}

/// The host profile as JSON: NSH's (`runtime`, `nshm`, `parts`) and `attrs`.
///
/// `attrs` is the linked nshm by name with their versions, as an object
/// (`{"nsh-icon":"0.2.5","nsh-longbridge":"0.1.0"}`): the form a host sends
/// to the service it fetches packages from. The versions are those of the
/// linked crates, never written by hand.
fn host_profile_json() -> &'static str {
    static JSON: OnceLock<String> = OnceLock::new();
    JSON.get_or_init(|| {
        let profile = nsh_engine::host_profile(&ui_sets());
        let attrs: serde_json::Map<String, serde_json::Value> = profile
            .nshm
            .iter()
            .filter(|nshm| !UNREPORTED.contains(&nshm.name.as_str()))
            .map(|nshm| (nshm.name.clone(), nshm.version.as_str().into()))
            .collect();
        let mut json = serde_json::to_value(&profile).unwrap_or_default();
        if let Some(object) = json.as_object_mut() {
            object.insert("attrs".to_owned(), attrs.into());
        }
        json.to_string()
    })
}

#[cfg(target_os = "ios")]
mod ios {
    use std::ffi::{CString, c_char};

    extern "C" fn register() {
        nsh_platform_ios::set_ui_sets(super::ui_sets());
    }

    /// Registers the UI sets when the image loads, before `main`:
    /// `set_ui_sets` is per process and must run before the first
    /// `NshAppView`. In `__mod_init_func` it needs no call from the app,
    /// which then only swaps the framework.
    #[used]
    // SAFETY: the section holds pointers to `extern "C" fn()` that dyld calls
    // once at load; `register` is one, and touches only this crate's state.
    #[unsafe(link_section = "__DATA,__mod_init_func")]
    static REGISTER: extern "C" fn() = register;

    /// The host profile ([`super::host_profile_json`]), to be freed with
    /// `nsh_string_free`. Its name starts with `nsh_` because the framework
    /// exports only `_nsh_*`.
    // SAFETY: the name is this crate's own, unused by `nsh-platform-ios`.
    #[unsafe(no_mangle)]
    extern "C" fn nsh_lb_host_profile() -> *mut c_char {
        CString::new(super::host_profile_json())
            .map(CString::into_raw)
            .unwrap_or(std::ptr::null_mut())
    }
}

// `nsh-platform-android` looks this symbol up with `dlsym` and takes its
// sets; without it the runtime falls back to `nsh/base` alone.
#[cfg(target_os = "android")]
nsh_android::ui_sets!(ui_sets());

#[cfg(target_os = "android")]
mod android {
    use nsh_android::jni::{JNIEnv, objects::JClass, sys::jstring};

    /// `com.longbridge.nsh.lb.NshLongbridge.hostProfile()`: the host profile
    /// ([`super::host_profile_json`]).
    // SAFETY: the name is the JNI name of a native method this crate's Java
    // class declares, with that method's signature.
    #[unsafe(no_mangle)]
    extern "system" fn Java_com_longbridge_nsh_lb_NshLongbridge_hostProfile<'local>(
        env: JNIEnv<'local>,
        _: JClass<'local>,
    ) -> jstring {
        match env.new_string(super::host_profile_json()) {
            Ok(json) => json.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    }
}
