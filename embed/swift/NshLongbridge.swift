// Compiled into the `NativeShell` module with NSH's own NativeShell.swift:
// an app that imports NativeShell has it.

import Foundation
internal import NativeShellC
internal import NshLongbridgeC

/// What this runtime offers packages: the host profile an app sends to the
/// service it fetches packages from.
public enum NshLongbridge {
    /// The host profile as JSON: `runtime` (the runtime's version), `nshm`
    /// (the linked Rust nshm with their versions), `parts` (the runtime parts
    /// built in) and `attrs` (see ``attrs``).
    public static let hostProfile: String = {
        guard let raw = nsh_lb_host_profile() else { return "{}" }
        defer { nsh_string_free(raw) }
        return String(cString: raw)
    }()

    private static let fields: [String: Any] =
        (try? JSONSerialization.jsonObject(with: Data(hostProfile.utf8))) as? [String: Any] ?? [:]

    /// The runtime's version, such as `0.10.0`.
    public static var runtimeVersion: String { fields["runtime"] as? String ?? "" }

    /// The linked nshm a package can require, by name, with their versions:
    /// `["nsh-icon": "0.2.5", "nsh-longbridge": "0.1.0"]`.
    public static var attrs: [String: String] { fields["attrs"] as? [String: String] ?? [:] }

    /// ``attrs`` as a JSON object with sorted keys.
    public static var attrsParam: String {
        guard let data = try? JSONSerialization.data(withJSONObject: attrs, options: [.sortedKeys]) else {
            return "{}"
        }
        return String(decoding: data, as: UTF8.self)
    }
}
