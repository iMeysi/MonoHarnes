pub mod ffi;
pub mod harness;
pub mod models;
pub mod providers;

#[cfg(target_os = "android")]
mod android_jni {
    use jni::objects::{JClass, JString};
    use jni::sys::jstring;
    use jni::JNIEnv;

    #[no_mangle]
    pub extern "system" fn Java_com_monoai_rust_RustBridge_dispatch<'local>(
        mut env: JNIEnv<'local>,
        _class: JClass<'local>,
        input: JString<'local>,
    ) -> jstring {
        let req_str: String = match env.get_string(&input) {
            Ok(s) => s.into(),
            Err(e) => {
                let err = serde_json::json!({
                    "ok": false,
                    "error": format!("JNI string error: {}", e)
                })
                .to_string();
                return env
                    .new_string(err)
                    .map(|s| s.into_raw())
                    .unwrap_or(std::ptr::null_mut());
            }
        };
        let resp_str = crate::ffi::handle_rpc_json(&req_str);
        match env.new_string(resp_str) {
            Ok(s) => s.into_raw(),
            Err(_) => std::ptr::null_mut(),
        }
    }
}
