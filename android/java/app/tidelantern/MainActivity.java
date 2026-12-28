package app.tidelantern;

import android.app.Activity;
import android.content.SharedPreferences;
import android.content.pm.ApplicationInfo;
import android.graphics.Color;
import android.net.wifi.WifiManager;
import android.opengl.GLSurfaceView;
import android.os.Bundle;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.webkit.JavascriptInterface;
import android.webkit.WebResourceRequest;
import android.webkit.WebResourceResponse;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import java.io.IOException;
import java.util.Collections;
import javax.microedition.khronos.egl.EGLConfig;
import javax.microedition.khronos.opengles.GL10;

/** A GL surface drawn by Rust with the menus and gauges, a see-through page, on top. */
public final class MainActivity extends Activity {
    private static final String HOST = "tidelantern.invalid";
    private FrameLayout root;
    private GLSurfaceView gl;
    private WebView page;
    private SharedPreferences store;
    /** The player's own saves, apart from the autosave so that writing that stays quick. */
    private SharedPreferences saves;
    private boolean front;
    /** Without it many phones drop the call that asks which rafts are open. */
    private WifiManager.MulticastLock hear;

    @Override protected void onCreate(Bundle b) {
        super.onCreate(b);
        store = getSharedPreferences("game", MODE_PRIVATE);
        saves = getSharedPreferences("saves", MODE_PRIVATE);
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        root = new FrameLayout(this);
        setContentView(root);
        Native.quality(store.getInt("quality", 0));
        surface();

        // Only in builds made with DEBUG=1.
        WebView.setWebContentsDebuggingEnabled((getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0);
        page = new WebView(this);
        page.setBackgroundColor(Color.TRANSPARENT);
        page.setOverScrollMode(View.OVER_SCROLL_NEVER);
        page.setVerticalScrollBarEnabled(false);
        page.setHorizontalScrollBarEnabled(false);
        page.getSettings().setJavaScriptEnabled(true);
        page.getSettings().setAllowFileAccess(false);
        page.getSettings().setTextZoom(100);
        page.getSettings().setMediaPlaybackRequiresUserGesture(false);
        page.addJavascriptInterface(new Bridge(), "TideApp");
        page.setWebViewClient(new WebViewClient() {
            // Only files packed in the app are ever served; the network is only used by the Rust side, for friends on the same Wi-Fi.
            @Override public WebResourceResponse shouldInterceptRequest(WebView v, WebResourceRequest r) {
                String p = r.getUrl().getPath();
                try {
                    if (HOST.equals(r.getUrl().getHost()) && p != null) {
                        String f = p.substring(1);
                        return new WebResourceResponse(f.endsWith(".woff2") ? "font/woff2" : "text/html", f.endsWith(".woff2") ? null : "utf-8", getAssets().open(f));
                    }
                } catch (IOException e) { /* falls through to not found */ }
                return new WebResourceResponse("text/plain", "utf-8", 404, "Not found", Collections.<String, String>emptyMap(), null);
            }
            @Override public boolean shouldOverrideUrlLoading(WebView v, WebResourceRequest r) { return true; }
        });
        root.addView(page, fill());
        page.loadUrl("https://" + HOST + "/index.html");
    }

    private static ViewGroup.LayoutParams fill() {
        return new FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT);
    }

    /** A new surface has a new GL context, so changing quality frees everything the old one held. */
    private void surface() {
        if (gl != null) { gl.onPause(); root.removeView(gl); }
        gl = new GLSurfaceView(this);
        gl.setEGLContextClientVersion(3);
        gl.setEGLConfigChooser(8, 8, 8, 0, 0, 0);
        gl.setPreserveEGLContextOnPause(true);
        final float density = getResources().getDisplayMetrics().density;
        gl.setRenderer(new GLSurfaceView.Renderer() {
            @Override public void onSurfaceCreated(GL10 g, EGLConfig c) { Native.created(); }
            @Override public void onSurfaceChanged(GL10 g, int w, int h) { Native.changed(w, h, density); }
            @Override public void onDrawFrame(GL10 g) { Native.frame(); }
        });
        root.addView(gl, 0, fill());
    }

    private void full() {
        getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
            | View.SYSTEM_UI_FLAG_LAYOUT_STABLE | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION);
    }
    @Override public void onWindowFocusChanged(boolean on) { super.onWindowFocusChanged(on); if (on) full(); }

    @Override protected void onResume() {
        super.onResume();
        front = true;
        try {
            if (hear == null) { hear = ((WifiManager) getApplicationContext().getSystemService(WIFI_SERVICE)).createMulticastLock("tidelantern"); hear.setReferenceCounted(false); }
            hear.acquire();
        } catch (RuntimeException e) { hear = null; }
        gl.onResume();
        page.onResume();
        page.evaluateJavascript("window.tideFront&&tideFront(true)", null);
    }
    @Override protected void onPause() {
        front = false;
        if (hear != null) hear.release();
        // The page saves first; only then is it put to sleep.
        page.evaluateJavascript("window.tideFront&&tideFront(false)", r -> { if (!front) page.onPause(); });
        gl.onPause();
        super.onPause();
    }
    @Override protected void onDestroy() {
        root.removeView(page);
        page.destroy();
        super.onDestroy();
    }
    @SuppressWarnings("deprecation")
    @Override public void onBackPressed() {
        page.evaluateJavascript("!!(window.tideBack&&tideBack())", r -> { if (!"true".equals(r)) moveTaskToBack(true); });
    }

    /** What the page can call, off the main thread. */
    private final class Bridge {
        @JavascriptInterface public String call(String name, String args) { return Native.call(name, args); }
        @JavascriptInterface public void send(String batch) { Native.send(batch); }
        private SharedPreferences at(String k) { return k.startsWith("tidelantern-1-s") ? saves : store; }
        @JavascriptInterface public String get(String k) { return at(k).getString("p-" + k, null); }
        @JavascriptInterface public void set(String k, String v) { at(k).edit().putString("p-" + k, v).apply(); }
        @JavascriptInterface public void del(String k) { at(k).edit().remove("p-" + k).apply(); }
        @JavascriptInterface public void quality(int q) {
            if (q == store.getInt("quality", 0)) return;
            store.edit().putInt("quality", q).apply();
            runOnUiThread(() -> { Native.quality(q); surface(); if (!front) gl.onPause(); });
        }
    }
}
