// The C ABI this crate adds to nsh-platform-ios's. It only compiles the Swift
// module: the framework ships no headers.
#pragma once

/// The host profile as JSON. Free it with nsh_string_free.
char *_Nullable nsh_lb_host_profile(void);
