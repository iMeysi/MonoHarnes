package com.monoai.rust;

public final class RustBridge {
    static {
        System.loadLibrary("monoai_core");
    }

    public static native String dispatch(String requestJson);
}
