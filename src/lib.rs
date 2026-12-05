use jni::objects::JObject;
use jni::JNIEnv;

#[no_mangle]
pub extern "system" fn Java_com_example_rustandroidengine_MainActivity_nativeTest(
    _env: JNIEnv,
    _activity: JObject,
) {
    println!("[RUST JNI] Native function called successfully!");
}
