//! The network code below asks Android for DNS servers, network changes and trusted certificates.
//! For that it needs the app's context, once, before anything else.
use jni::objects::{JClass, JObject};
use jni::EnvUnowned;

#[no_mangle]
pub extern "system" fn Java_ch_familyalbum_Native_init(mut env: EnvUnowned, _: JClass, context: JObject) {
    android_logger::init_once(android_logger::Config::default().with_tag("FamilyAlbum").with_max_level(log::LevelFilter::Warn));
    env.with_env(|env| -> jni::errors::Result<()> {
        let global = env.new_global_ref(&context)?;
        // SAFETY: called once by the app class; the reference is never released.
        unsafe { ndk_context::initialize_android_context(env.get_java_vm()?.get_raw().cast(), global.as_raw().cast()) };
        std::mem::forget(global);
        rustls_platform_verifier::android::init_with_env(env, context)
    })
    .resolve::<jni::errors::LogErrorAndDefault>();
}
