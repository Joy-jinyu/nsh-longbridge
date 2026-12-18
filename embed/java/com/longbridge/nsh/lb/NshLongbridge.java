package com.longbridge.nsh.lb;

import org.json.JSONException;
import org.json.JSONObject;

/**
 * What this runtime offers packages: the host profile an app sends to the service it fetches
 * packages from. Interim: NSH's own API gives the profile in a later release, and this class goes
 * then.
 *
 * <p>The package is under {@code com.longbridge.nsh}, so the rule the aar ships ({@code -keep
 * class com.longbridge.nsh.** { *; }}) keeps it.
 */
public final class NshLongbridge {
    static {
        System.loadLibrary("nsh");
    }

    private NshLongbridge() {}

    /**
     * NSH's host profile as JSON: {@code runtime} (the runtime's version), {@code nshm} (the linked
     * Rust nshm with their versions) and {@code parts} (the runtime parts built in).
     */
    public static native String hostProfile();

    /** The runtime's version, such as {@code 0.10.0}. */
    public static String runtimeVersion() {
        try {
            return new JSONObject(hostProfile()).optString("runtime");
        } catch (JSONException e) {
            return "";
        }
    }
}
