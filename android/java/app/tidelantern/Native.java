package app.tidelantern;

/** The Rust side, src/native.rs. */
final class Native {
    static { System.loadLibrary("tidelantern"); }
    static native String call(String name, String args);
    static native void send(String batch);
    static native void quality(int q);
    static native void created();
    static native void changed(int w, int h, float density);
    static native void frame();
}
