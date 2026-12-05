package com.example.rustandroidengine;

import android.app.Activity;
import android.os.Bundle;
import android.graphics.Color;
import android.view.Gravity;
import android.widget.TextView;

public class MainActivity extends Activity {

    static {
        System.loadLibrary("rust_android_engine");
    }

    private native void nativeTest();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        TextView text = new TextView(this);
        text.setText(
            "WARNET SIMULATOR\n\n" +
            "RUST JNI TEST\n\n" +
            "Android: RUNNING\n" +
            "Rust Library: LOADED\n" +
            "JNI: TESTING\n\n" +
            "Waiting for Rust..."
        );

        text.setTextSize(22);
        text.setTextColor(Color.WHITE);
        text.setGravity(Gravity.CENTER);
        text.setBackgroundColor(Color.rgb(21, 25, 35));

        setContentView(text);

        nativeTest();

        text.setText(
            "WARNET SIMULATOR\n\n" +
            "RUST JNI TEST\n\n" +
            "Android: RUNNING\n" +
            "Rust Library: LOADED\n" +
            "JNI: SUCCESS\n\n" +
            "Native function called!"
        );
    }
}
