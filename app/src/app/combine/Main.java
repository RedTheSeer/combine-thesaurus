package app.combine;

import android.app.Activity;
import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.res.AssetFileDescriptor;
import android.content.res.Configuration;
import android.graphics.drawable.ColorDrawable;
import android.os.Build;
import android.os.Bundle;
import android.speech.tts.TextToSpeech;
import android.view.View;
import android.webkit.JavascriptInterface;
import android.webkit.ValueCallback;
import android.webkit.WebView;
import java.io.FileInputStream;
import java.nio.ByteBuffer;
import java.nio.channels.FileChannel;
import java.nio.charset.StandardCharsets;
import java.util.Locale;

/** Android will only start Java, so this opens the window, hands words to Rust and speaks. Nothing clever lives here. */
public final class Main extends Activity {
    private WebView web;
    private TextToSpeech voice;
    private volatile boolean canSpeak;
    private volatile boolean dark;
    private ByteBuffer words;

    @Override protected void onCreate(Bundle state) {
        super.onCreate(state);
        web = new WebView(this);
        web.getSettings().setJavaScriptEnabled(true);
        web.getSettings().setDomStorageEnabled(true);
        web.setOverScrollMode(View.OVER_SCROLL_NEVER);
        web.addJavascriptInterface(this, "Phone");
        setContentView(web);
        paint();
        web.loadUrl("file:///android_asset/index.html");
        voice = new TextToSpeech(getApplicationContext(), new TextToSpeech.OnInitListener() {
            @Override public void onInit(int status) {
                if (status != TextToSpeech.SUCCESS || voice == null) return;
                try {
                    int r = voice.setLanguage(Locale.UK);
                    if (r < 0) r = voice.setLanguage(Locale.ENGLISH);
                    canSpeak = r >= 0;
                } catch (RuntimeException e) { canSpeak = false; }
            }
        });
    }

    private void paint() {
        dark = (getResources().getConfiguration().uiMode & Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES;
        int bg = dark ? 0xFF23102F : 0xFFE6D9FB;
        getWindow().setBackgroundDrawable(new ColorDrawable(bg));
        web.setBackgroundColor(bg);
        getWindow().setStatusBarColor(bg);
        boolean lightNav = Build.VERSION.SDK_INT >= 26;
        getWindow().setNavigationBarColor(dark || lightNav ? bg : 0xFF23102F);
        int flags = 0;
        if (!dark) flags = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR | (lightNav ? 0x10 : 0); // 0x10: dark buttons on a light navigation bar
        getWindow().getDecorView().setSystemUiVisibility(flags);
    }

    @Override public void onConfigurationChanged(Configuration c) {
        super.onConfigurationChanged(c);
        paint();
        web.evaluateJavascript("theme()", null);
    }

    @Override public void onBackPressed() {
        web.evaluateJavascript("closeCard()", new ValueCallback<String>() {
            @Override public void onReceiveValue(String closed) { if (!"true".equals(closed)) finish(); }
        });
    }

    @Override protected void onPause() { super.onPause(); if (canSpeak) voice.stop(); }

    @Override protected void onDestroy() {
        canSpeak = false;
        if (voice != null) voice.shutdown();
        voice = null;
        web.destroy();
        super.onDestroy();
    }

    /** The dictionary is mapped straight from the APK, so it never sits in memory twice. */
    private synchronized ByteBuffer words() throws java.io.IOException {
        if (words == null) {
            AssetFileDescriptor f = getAssets().openFd("words.bin");
            FileInputStream in = new FileInputStream(f.getFileDescriptor());
            words = in.getChannel().map(FileChannel.MapMode.READ_ONLY, f.getStartOffset(), f.getLength());
            f.close();
        }
        return words;
    }

    @JavascriptInterface public String pair(String a, String b, int seed, String own) {
        try {
            byte[] out = Engine.pair(words(), a.getBytes(StandardCharsets.UTF_8), b.getBytes(StandardCharsets.UTF_8), seed, own.getBytes(StandardCharsets.UTF_8));
            return out == null ? "{\"broken\":1}" : new String(out, StandardCharsets.UTF_8);
        } catch (Throwable t) {
            return "{\"broken\":1}";
        }
    }

    @JavascriptInterface public boolean copy(final String text) {
        runOnUiThread(new Runnable() {
            @Override public void run() {
                ((ClipboardManager) getSystemService(CLIPBOARD_SERVICE)).setPrimaryClip(ClipData.newPlainText("My dictionary", text));
            }
        });
        return true;
    }

    @JavascriptInterface public boolean dark() { return dark; }

    @JavascriptInterface public boolean speak(String text) {
        TextToSpeech v = voice;
        return canSpeak && v != null && v.speak(text, TextToSpeech.QUEUE_FLUSH, null, "word") == TextToSpeech.SUCCESS;
    }
}
