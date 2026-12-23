package app.combine;

/** The Rust side. */
final class Engine {
    static { System.loadLibrary("combine"); }
    static native byte[] pair(java.nio.ByteBuffer words, byte[] a, byte[] b, int seed, byte[] own);
}
