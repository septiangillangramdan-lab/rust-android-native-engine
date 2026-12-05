package com.example.rustandroidengine;

import android.app.Activity;
import android.os.Bundle;
import android.graphics.Color;
import android.view.Gravity;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.widget.FrameLayout;
import android.widget.TextView;

public class MainActivity extends Activity
        implements SurfaceHolder.Callback {

    static {
        System.loadLibrary("rust_android_engine");
    }

    private native void nativeSurfaceCreated(Surface surface);
    private native void nativeSurfaceChanged(int width, int height);
    private native boolean nativeSurfaceReady();
    private native String nativeStartRenderer(int width, int height);
    private native void nativeSurfaceDestroyed();

    private TextView statusText;
    private boolean rendererStarted = false;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        FrameLayout layout = new FrameLayout(this);

        SurfaceView surfaceView = new SurfaceView(this);
        surfaceView.getHolder().addCallback(this);

        statusText = new TextView(this);
        statusText.setTextSize(18);
        statusText.setTextColor(Color.WHITE);
        statusText.setGravity(Gravity.CENTER);
        statusText.setBackgroundColor(0xCC151923);

        layout.addView(surfaceView);
        layout.addView(statusText);

        setContentView(layout);

        showStatus("WAITING FOR GPU");
    }

    private void showStatus(String message) {
        statusText.setText(
            "WARNET SIMULATOR\n\n" +
            "ENGINE v0.2.5\n\n" +
            "Android: RUNNING\n" +
            "Rust JNI: CONNECTED\n" +
            "Native Surface: READY\n\n" +
            message
        );
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        nativeSurfaceCreated(holder.getSurface());
        showStatus("GPU: PREPARING");
    }

    @Override
    public void surfaceChanged(
            SurfaceHolder holder,
            int format,
            int width,
            int height
    ) {
        nativeSurfaceChanged(width, height);

        if (nativeSurfaceReady() && !rendererStarted) {
            rendererStarted = true;

            showStatus("GPU: INITIALIZING RENDERER");

            new Thread(() -> {
                String result = nativeStartRenderer(width, height);

                runOnUiThread(() -> {
                    showStatus(
                        result == null ? "GPU TEST ERROR" : result
                    );
                });
            }).start();
        }
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        nativeSurfaceDestroyed();
        rendererStarted = false;
        showStatus("SURFACE DESTROYED");
    }
}
