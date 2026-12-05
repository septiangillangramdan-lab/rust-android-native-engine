mod engine;

use jni::objects::JClass;
use jni::sys::jstring;
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeMessage(
    env: JNIEnv,
    _class: JClass,
) -> jstring {
    let mut engine = engine::Engine::new();

    engine.initialize();

    engine.update(0.016);

    engine.render();

    engine.shutdown();

    let message = "Hello dari Rust Android Native Engine v0.1.0!";

    env.new_string(message)
        .expect("Gagal membuat Java String")
        .into_raw()
}
