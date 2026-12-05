package com.example.rustandroidengine;

import android.app.Activity;
import android.os.Bundle;
import android.widget.TextView;

public class MainActivity extends Activity {

    static {
        System.loadLibrary("rust_android_engine");
    }

    private static native String nativeMessage();

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        TextView text = new TextView(this);
        text.setText(nativeMessage());
        text.setTextSize(22);
        text.setPadding(40, 80, 40, 40);

        setContentView(text);
    }
}
