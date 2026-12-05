package com.example.rustandroidengine;

import android.app.Activity;
import android.os.Bundle;
import android.graphics.Color;
import android.view.Gravity;
import android.widget.TextView;

public class MainActivity extends Activity {

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        TextView text = new TextView(this);
        text.setText(
            "WARNET SIMULATOR\n\n" +
            "ANDROID TEST\n\n" +
            "Activity: RUNNING\n" +
            "GPU: DISABLED\n" +
            "Rust JNI: DISABLED\n\n" +
            "Android basic test successful."
        );

        text.setTextSize(22);
        text.setTextColor(Color.WHITE);
        text.setGravity(Gravity.CENTER);
        text.setBackgroundColor(Color.rgb(21, 25, 35));

        setContentView(text);
    }
}
