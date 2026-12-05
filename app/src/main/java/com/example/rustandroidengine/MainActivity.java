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
    private native String nativeGpuProbe();
    private native void nativeSurfaceDestroyed();

    private TextView statusText;
    private boolean gpuProbeStarted = false;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        FrameLayout layout = new FrameLayout(this);

        SurfaceView surfaceView = new SurfaceView(this);
        surfaceView.getHolder().addCallback(this);

        statusText = new TextView(this);
        statusText.setTextSize(19);
        statusText.setTextColor(Color.WHITE);
        statusText.setGravity(Gravity.CENTER);
        statusText.setBackgroundColor(0xCC151923);

        layout.addView(surfaceView);
        layout.addView(statusText);

        setContentView(layout);
        showStatus("WAITING FOR SURFACE");
    }

    private void showStatus(String message) {
        statusText.setText(
            "WARNET SIMULATOR\n\n" +
            "ENGINE v0.2.4\n\n" +
            "Android: RUNNING\n" +
            "Rust JNI: CONNECTED\n" +
            "Native Surface: READY\n\n" +
            message
        );
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        nativeSurfaceCreated(holder.getSurface());
        showStatus("GPU: WAITING");
    }

    @Override
    public void surfaceChanged(
            SurfaceHolder holder,
            int format,
            int width,
            int height
    ) {
        nativeSurfaceChanged(width, height);

        if (nativeSurfaceReady() && !gpuProbeStarted) {
            gpuProbeStarted = true;
            showStatus("GPU: INITIALIZING...");

            new Thread(() -> {
                String result = nativeGpuProbe();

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
        showStatus("SURFACE DESTROYED");
    }
}
