// Compiled into the `NativeShell` module with NSH's own NativeShell.swift:
// an app that imports NativeShell has it.

import Foundation
internal import NativeShellC
internal import NshLongbridgeC

/// What this runtime offers packages: the host profile an app sends to the
/// service it fetches packages from. Interim: NSH's own API gives the profile
/// in a later release, and this type goes then.
public enum NshLongbridge {
    /// NSH's host profile as JSON: `runtime` (the runtime's version), `nshm`
    /// (the linked Rust nshm with their versions) and `parts` (the runtime
    /// parts built in).
    public static let hostProfile: String = {
        guard let raw = nsh_lb_host_profile() else { return "{}" }
        defer { nsh_string_free(raw) }
        return String(cString: raw)
    }()

    private static let fields: [String: Any] =
        (try? JSONSerialization.jsonObject(with: Data(hostProfile.utf8))) as? [String: Any] ?? [:]

    /// The runtime's version, such as `0.10.0`.
    public static var runtimeVersion: String { fields["runtime"] as? String ?? "" }
}
