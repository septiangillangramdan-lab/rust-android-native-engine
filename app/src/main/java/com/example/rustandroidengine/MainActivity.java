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
    private native void nativeSurfaceDestroyed();

    private TextView statusText;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        FrameLayout layout = new FrameLayout(this);

        SurfaceView surfaceView = new SurfaceView(this);
        surfaceView.getHolder().addCallback(this);

        statusText = new TextView(this);
        statusText.setText(
            "WARNET SIMULATOR\n\n" +
            "ENGINE v0.2.2\n\n" +
            "Android: RUNNING\n" +
            "Rust JNI: CONNECTED\n" +
            "Native Surface: WAITING\n\n" +
            "GPU: NOT ENABLED"
        );

        statusText.setTextSize(20);
        statusText.setTextColor(Color.WHITE);
        statusText.setGravity(Gravity.CENTER);
        statusText.setBackgroundColor(0xCC151923);

        layout.addView(surfaceView);
        layout.addView(statusText);

        setContentView(layout);
    }

    @Override
    public void surfaceCreated(SurfaceHolder holder) {
        nativeSurfaceCreated(holder.getSurface());

        statusText.setText(
            "WARNET SIMULATOR\n\n" +
            "ENGINE v0.2.2\n\n" +
            "Android: RUNNING\n" +
            "Rust JNI: CONNECTED\n" +
            "Native Surface: CREATED\n\n" +
            "GPU: NOT ENABLED"
        );
    }

    @Override
    public void surfaceChanged(
            SurfaceHolder holder,
            int format,
            int width,
            int height
    ) {
        nativeSurfaceChanged(width, height);

        statusText.setText(
            "WARNET SIMULATOR\n\n" +
            "ENGINE v0.2.2\n\n" +
            "Android: RUNNING\n" +
            "Rust JNI: CONNECTED\n" +
            "Native Surface: READY\n" +
            "Resolution: " + width + " x " + height +
            "\n\nGPU: NOT ENABLED"
        );
    }

    @Override
    public void surfaceDestroyed(SurfaceHolder holder) {
        nativeSurfaceDestroyed();

        statusText.setText(
            "WARNET SIMULATOR\n\n" +
            "Native Surface: DESTROYED"
        );
    }
}
