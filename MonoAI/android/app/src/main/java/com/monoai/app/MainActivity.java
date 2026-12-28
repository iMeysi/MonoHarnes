package com.monoai.app;

import android.Manifest;
import android.annotation.SuppressLint;
import android.content.ContentResolver;
import android.content.ContentValues;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.provider.MediaStore;
import android.util.Base64;
import android.view.View;
import android.view.ViewGroup;
import android.webkit.JavascriptInterface;
import android.webkit.PermissionRequest;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;
import android.widget.Toast;

import androidx.activity.OnBackPressedCallback;
import androidx.activity.result.ActivityResultLauncher;
import androidx.activity.result.contract.ActivityResultContracts;
import androidx.annotation.NonNull;
import androidx.appcompat.app.AppCompatActivity;
import androidx.core.app.ActivityCompat;
import androidx.core.content.ContextCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import org.json.JSONObject;

import java.io.BufferedInputStream;
import java.io.BufferedReader;
import java.io.File;
import java.io.FileOutputStream;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.Iterator;
import java.util.concurrent.ConcurrentHashMap;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.zip.GZIPInputStream;

public class MainActivity extends AppCompatActivity {

    private static final int REQ_RECORD_AUDIO = 1001;
    private final ExecutorService httpPool = Executors.newCachedThreadPool();
    private final ConcurrentHashMap<String, HttpURLConnection> activeConns = new ConcurrentHashMap<>();
    private final ConcurrentHashMap<String, Boolean> cancelledIds = new ConcurrentHashMap<>();

    private WebView webView;
    private ValueCallback<Uri[]> filePathCallback;
    private PermissionRequest pendingWebPermission;

    private final ActivityResultLauncher<Intent> fileChooserLauncher =
            registerForActivityResult(new ActivityResultContracts.StartActivityForResult(), result -> {
                if (filePathCallback == null) return;
                Uri[] results = null;
                if (result.getResultCode() == RESULT_OK && result.getData() != null) {
                    Intent data = result.getData();
                    if (data.getClipData() != null) {
                        int count = data.getClipData().getItemCount();
                        results = new Uri[count];
                        for (int i = 0; i < count; i++) {
                            results[i] = data.getClipData().getItemAt(i).getUri();
                        }
                    } else if (data.getData() != null) {
                        results = new Uri[]{data.getData()};
                    }
                }
                filePathCallback.onReceiveValue(results);
                filePathCallback = null;
            });

    private void emitJs(final String jsCall) {
        runOnUiThread(() -> {
            if (webView != null) {
                webView.evaluateJavascript(jsCall, null);
            }
        });
    }

    private static String toB64(String s) {
        if (s == null) return "";
        return Base64.encodeToString(s.getBytes(StandardCharsets.UTF_8), Base64.NO_WRAP);
    }

    private static String toB64Bytes(byte[] data, int len) {
        if (data == null || len <= 0) return "";
        return Base64.encodeToString(data, 0, len, Base64.NO_WRAP);
    }

    public class AndroidBridge {
        @JavascriptInterface
        public boolean isNativeAndroid() {
            return true;
        }

        @JavascriptInterface
        public void cancelHttpRequest(final String reqId) {
            if (reqId == null) return;
            cancelledIds.put(reqId, Boolean.TRUE);
            HttpURLConnection conn = activeConns.remove(reqId);
            if (conn != null) {
                httpPool.execute(() -> {
                    try {
                        conn.disconnect();
                    } catch (Throwable ignored) {}
                });
            }
        }

        @JavascriptInterface
        public void httpRequestStream(
                final String reqId,
                final String urlStr,
                final String method,
                final String headersJson,
                final String bodyStr
        ) {
            httpPool.execute(() -> {
                HttpURLConnection conn = null;
                try {
                    if (Boolean.TRUE.equals(cancelledIds.get(reqId))) {
                        emitJs("window.__onAndroidHttpError('" + reqId + "','" + toB64("ABORTED") + "')");
                        return;
                    }

                    URL url = new URL(urlStr);
                    conn = (HttpURLConnection) url.openConnection();
                    activeConns.put(reqId, conn);

                    String httpMethod = (method == null || method.trim().isEmpty()) ? "GET" : method.trim().toUpperCase();
                    conn.setRequestMethod(httpMethod);
                    conn.setInstanceFollowRedirects(true);
                    conn.setConnectTimeout(30000);
                    conn.setReadTimeout(120000);
                    conn.setUseCaches(false);
                    conn.setRequestProperty("User-Agent", "MonoAI-Harness-Android/3.7");
                    conn.setRequestProperty("Accept-Encoding", "gzip");

                    if (headersJson != null && !headersJson.isEmpty()) {
                        JSONObject hObj = new JSONObject(headersJson);
                        Iterator<String> keys = hObj.keys();
                        while (keys.hasNext()) {
                            String k = keys.next();
                            if (k != null && !k.equalsIgnoreCase("Origin")) {
                                conn.setRequestProperty(k, hObj.optString(k, ""));
                            }
                        }
                    }

                    if (bodyStr != null && !bodyStr.isEmpty() && !"GET".equals(httpMethod) && !"HEAD".equals(httpMethod)) {
                        conn.setDoOutput(true);
                        byte[] outBytes = bodyStr.getBytes(StandardCharsets.UTF_8);
                        conn.setFixedLengthStreamingMode(outBytes.length);
                        try (OutputStream os = conn.getOutputStream()) {
                            os.write(outBytes);
                            os.flush();
                        }
                    }

                    int status = conn.getResponseCode();
                    String contentType = conn.getContentType();
                    if (contentType == null) contentType = "application/json";
                    String contentEncoding = conn.getContentEncoding();

                    JSONObject headObj = new JSONObject();
                    headObj.put("id", reqId);
                    headObj.put("status", status);
                    headObj.put("contentType", contentType);
                    emitJs("window.__onAndroidHttpHead('" + toB64(headObj.toString()) + "')");

                    InputStream rawIn = (status >= 200 && status < 400)
                            ? conn.getInputStream()
                            : conn.getErrorStream();

                    if (rawIn != null) {
                        InputStream streamIn = (contentEncoding != null && contentEncoding.toLowerCase().contains("gzip"))
                                ? new GZIPInputStream(new BufferedInputStream(rawIn))
                                : new BufferedInputStream(rawIn);

                        boolean isSse = contentType.toLowerCase().contains("text/event-stream");
                        if (isSse) {
                            try (BufferedReader reader = new BufferedReader(new InputStreamReader(streamIn, StandardCharsets.UTF_8))) {
                                String line;
                                while ((line = reader.readLine()) != null) {
                                    if (Boolean.TRUE.equals(cancelledIds.get(reqId))) {
                                        emitJs("window.__onAndroidHttpError('" + reqId + "','" + toB64("ABORTED") + "')");
                                        return;
                                    }
                                    emitJs("window.__onAndroidHttpChunk('" + reqId + "','" + toB64(line + "\n") + "')");
                                }
                            }
                        } else {
                            byte[] buf = new byte[4096];
                            int n;
                            while ((n = streamIn.read(buf)) != -1) {
                                if (Boolean.TRUE.equals(cancelledIds.get(reqId))) {
                                    emitJs("window.__onAndroidHttpError('" + reqId + "','" + toB64("ABORTED") + "')");
                                    return;
                                }
                                emitJs("window.__onAndroidHttpChunk('" + reqId + "','" + toB64Bytes(buf, n) + "')");
                            }
                            streamIn.close();
                        }
                    }

                    emitJs("window.__onAndroidHttpEnd('" + reqId + "')");
                } catch (Throwable t) {
                    boolean aborted = Boolean.TRUE.equals(cancelledIds.get(reqId));
                    String msg = aborted
                            ? "ABORTED"
                            : (t.getMessage() != null && !t.getMessage().trim().isEmpty()
                                ? t.getClass().getSimpleName() + ": " + t.getMessage()
                                : t.toString());
                    emitJs("window.__onAndroidHttpError('" + reqId + "','" + toB64(msg) + "')");
                } finally {
                    activeConns.remove(reqId);
                    cancelledIds.remove(reqId);
                    if (conn != null) {
                        try {
                            conn.disconnect();
                        } catch (Throwable ignored) {}
                    }
                }
            });
        }

        @JavascriptInterface
        public String saveFile(String filename, String mimeType, String base64Data) {
            try {
                byte[] bytes = Base64.decode(base64Data, Base64.DEFAULT);
                String safeName = (filename == null || filename.trim().isEmpty())
                        ? "monoai-export.zip"
                        : filename.replaceAll("[^a-zA-Z0-9._-]", "_");
                String safeMime = (mimeType == null || mimeType.trim().isEmpty())
                        ? "application/octet-stream"
                        : mimeType;

                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    ContentValues values = new ContentValues();
                    values.put(MediaStore.Downloads.DISPLAY_NAME, safeName);
                    values.put(MediaStore.Downloads.MIME_TYPE, safeMime);
                    values.put(MediaStore.Downloads.RELATIVE_PATH, Environment.DIRECTORY_DOWNLOADS + "/MonoAI");
                    ContentResolver resolver = getContentResolver();
                    Uri uri = resolver.insert(MediaStore.Downloads.EXTERNAL_CONTENT_URI, values);
                    if (uri != null) {
                        try (OutputStream out = resolver.openOutputStream(uri)) {
                            if (out != null) out.write(bytes);
                        }
                        runOnUiThread(() -> Toast.makeText(
                                MainActivity.this,
                                "Saved to Downloads/MonoAI/" + safeName,
                                Toast.LENGTH_LONG
                        ).show());
                        return "ok";
                    }
                }
                File dir = getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS);
                if (dir != null && !dir.exists()) dir.mkdirs();
                File outFile = new File(dir, safeName);
                try (FileOutputStream fos = new FileOutputStream(outFile)) {
                    fos.write(bytes);
                }
                runOnUiThread(() -> Toast.makeText(
                        MainActivity.this,
                        "Saved: " + outFile.getAbsolutePath(),
                        Toast.LENGTH_LONG
                ).show());
                return "ok";
            } catch (Exception e) {
                runOnUiThread(() -> Toast.makeText(
                        MainActivity.this,
                        "Save failed: " + e.getMessage(),
                        Toast.LENGTH_LONG
                ).show());
                return "error:" + e.getMessage();
            }
        }
    }

    @SuppressLint({"SetJavaScriptEnabled", "JavascriptInterface"})
    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        getWindow().setStatusBarColor(Color.parseColor("#050506"));
        getWindow().setNavigationBarColor(Color.parseColor("#050506"));
        WindowInsetsControllerCompat insetsController =
                new WindowInsetsControllerCompat(getWindow(), getWindow().getDecorView());
        insetsController.setAppearanceLightStatusBars(false);
        insetsController.setAppearanceLightNavigationBars(false);

        FrameLayout root = new FrameLayout(this);
        root.setBackgroundColor(Color.parseColor("#050506"));
        root.setFitsSystemWindows(true);

        webView = new WebView(this);
        webView.setBackgroundColor(Color.parseColor("#050506"));
        webView.setOverScrollMode(View.OVER_SCROLL_NEVER);
        webView.setLayerType(View.LAYER_TYPE_HARDWARE, null);
        webView.addJavascriptInterface(new AndroidBridge(), "AndroidBridge");
        root.addView(webView, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.MATCH_PARENT
        ));
        setContentView(root);

        WebSettings settings = webView.getSettings();
        settings.setJavaScriptEnabled(true);
        settings.setDomStorageEnabled(true);
        settings.setDatabaseEnabled(true);
        settings.setAllowFileAccess(true);
        settings.setAllowContentAccess(true);
        settings.setAllowFileAccessFromFileURLs(true);
        settings.setAllowUniversalAccessFromFileURLs(true);
        settings.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);
        settings.setMediaPlaybackRequiresUserGesture(false);
        settings.setLoadWithOverviewMode(true);
        settings.setUseWideViewPort(true);
        settings.setSupportZoom(false);
        settings.setBuiltInZoomControls(false);
        settings.setDisplayZoomControls(false);
        settings.setCacheMode(WebSettings.LOAD_DEFAULT);

        webView.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
                Uri uri = request.getUrl();
                String scheme = uri.getScheme();
                if ("http".equalsIgnoreCase(scheme) || "https".equalsIgnoreCase(scheme)) {
                    try {
                        startActivity(new Intent(Intent.ACTION_VIEW, uri));
                    } catch (Exception ignored) {}
                    return true;
                }
                return false;
            }
        });

        webView.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onShowFileChooser(
                    WebView webView,
                    ValueCallback<Uri[]> callback,
                    FileChooserParams fileChooserParams
            ) {
                if (filePathCallback != null) filePathCallback.onReceiveValue(null);
                filePathCallback = callback;
                try {
                    Intent intent = new Intent(Intent.ACTION_GET_CONTENT);
                    intent.addCategory(Intent.CATEGORY_OPENABLE);
                    intent.setType("*/*");
                    if (fileChooserParams != null && fileChooserParams.getMode() == FileChooserParams.MODE_OPEN_MULTIPLE) {
                        intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
                    }
                    fileChooserLauncher.launch(Intent.createChooser(intent, "Select file for MonoAI"));
                    return true;
                } catch (Exception e) {
                    filePathCallback = null;
                    return false;
                }
            }

            @Override
            public void onPermissionRequest(final PermissionRequest request) {
                runOnUiThread(() -> {
                    boolean needsAudio = false;
                    for (String res : request.getResources()) {
                        if (PermissionRequest.RESOURCE_AUDIO_CAPTURE.equals(res)) {
                            needsAudio = true;
                        }
                    }
                    if (needsAudio && ContextCompat.checkSelfPermission(
                            MainActivity.this, Manifest.permission.RECORD_AUDIO
                    ) != PackageManager.PERMISSION_GRANTED) {
                        pendingWebPermission = request;
                        ActivityCompat.requestPermissions(
                                MainActivity.this,
                                new String[]{Manifest.permission.RECORD_AUDIO},
                                REQ_RECORD_AUDIO
                        );
                    } else {
                        request.grant(request.getResources());
                    }
                });
            }
        });

        getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
            @Override
            public void handleOnBackPressed() {
                webView.evaluateJavascript(
                        "(function(){ return (window.handleAndroidBack && window.handleAndroidBack()) ? 'handled' : 'exit'; })()",
                        value -> {
                            if (value != null && value.contains("handled")) {
                                return;
                            }
                            if (webView.canGoBack()) {
                                webView.goBack();
                            } else {
                                moveTaskToBack(true);
                            }
                        }
                );
            }
        });

        if (savedInstanceState != null) {
            webView.restoreState(savedInstanceState);
        } else {
            webView.loadUrl("file:///android_asset/monoai.html");
        }
    }

    @Override
    public void onRequestPermissionsResult(int requestCode, @NonNull String[] permissions, @NonNull int[] grantResults) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults);
        if (requestCode == REQ_RECORD_AUDIO && pendingWebPermission != null) {
            if (grantResults.length > 0 && grantResults[0] == PackageManager.PERMISSION_GRANTED) {
                pendingWebPermission.grant(pendingWebPermission.getResources());
            } else {
                pendingWebPermission.deny();
            }
            pendingWebPermission = null;
        }
    }

    @Override
    protected void onSaveInstanceState(@NonNull Bundle outState) {
        super.onSaveInstanceState(outState);
        if (webView != null) {
            webView.saveState(outState);
        }
    }

    @Override
    protected void onDestroy() {
        for (HttpURLConnection c : activeConns.values()) {
            try { c.disconnect(); } catch (Throwable ignored) {}
        }
        activeConns.clear();
        httpPool.shutdownNow();
        if (webView != null) {
            webView.destroy();
            webView = null;
        }
        super.onDestroy();
    }
}
