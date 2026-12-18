package com.longbridge.nsh.lb;

import org.json.JSONException;
import org.json.JSONObject;

/**
 * What this runtime offers packages: the host profile an app sends to the service it fetches
 * packages from.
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
     * The host profile as JSON: {@code runtime} (the runtime's version), {@code nshm} (the linked
     * Rust nshm with their versions), {@code parts} (the runtime parts built in) and {@code attrs}
     * (see {@link #attrsParam()}).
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

    /**
     * The linked nshm a package can require, by name, with their versions, as a JSON object:
     * {@code {"nsh-icon":"0.2.5","nsh-longbridge":"0.1.0"}}.
     */
    public static String attrsParam() {
        try {
            JSONObject attrs = new JSONObject(hostProfile()).optJSONObject("attrs");
            return attrs == null ? "{}" : attrs.toString();
        } catch (JSONException e) {
            return "{}";
        }
    }
}
