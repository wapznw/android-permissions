use crate::error::{Error, Result};
use crate::Permission;
use jni::objects::{GlobalRef, JBooleanArray, JClass, JObject, JObjectArray, JString, JValue};
use jni::{AttachGuard, JNIEnv, JavaVM, NativeMethod};
use log::{debug, info};
use std::collections::HashMap;
use std::ffi::c_void;
#[cfg(feature = "async")]
use std::future::Future;

#[cfg(feature = "async")]
use futures_channel::oneshot;

const DEX_BYTES: &'static [u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/permission_manager.dex"));

pub struct PermissionManager {
    vm: JavaVM,
    activity: GlobalRef,
    class_loader: GlobalRef,
}

impl PermissionManager {
    fn new(vm: JavaVM, activity: GlobalRef, class_loader: GlobalRef) -> Self {
        Self {
            vm,
            activity,
            class_loader,
        }
    }

    pub fn create(vm: JavaVM, activity: JObject) -> Result<Self> {
        let mut env = vm.attach_current_thread()?;

        let activity_ref = env.new_global_ref(activity)?;

        let class_loader_ref = load_dex_and_create_classloader(&mut env, &activity_ref)?;

        let methods = [NativeMethod {
            name: "nativeOnRequestResult".into(),
            sig: "(J[Ljava/lang/String;[Z)V".into(),
            fn_ptr: native_on_request_result as *mut c_void,
        }];
        let fragment_class = find_permission_fragment_class(&mut env, class_loader_ref.as_obj())?;

        env.register_native_methods(fragment_class, &methods)
            .expect("Failed to register native methods");
        info!("Native methods for PermissionFragment registered successfully.");

        drop(env);

        Ok(Self::new(vm, activity_ref, class_loader_ref))
    }

    #[cfg(feature = "android-activity")]
    pub fn create_from_android_app(app: &android_activity::AndroidApp) -> Result<Self> {
        use jni::sys::JNIInvokeInterface_;
        use jni::sys::_jobject;
        unsafe {
            Self::create(
                JavaVM::from_raw(app.vm_as_ptr() as *mut *const JNIInvokeInterface_).unwrap(),
                JObject::from_raw(app.activity_as_ptr() as *mut _jobject),
            )
        }
    }

    pub fn get_env<'a>(&'a self) -> Result<AttachGuard<'a>> {
        Ok(self.vm.attach_current_thread()?)
    }

    pub fn activity(&self) -> &JObject {
        self.activity.as_obj()
    }

    pub fn class_loader(&self) -> &JObject {
        self.class_loader.as_obj()
    }

    // Check single permission
    pub fn check(&self, permission: &Permission) -> Result<bool> {
        let mut env = self.get_env()?;
        let fragment_class = find_permission_fragment_class(&mut env, self.class_loader())?;

        let permission_jstr = env.new_string(permission.as_str())?;

        let result = env.call_static_method(
            fragment_class,
            "checkPermission",
            "(Landroid/app/Activity;Ljava/lang/String;)Z",
            &[
                JValue::Object(self.activity()),
                JValue::Object(permission_jstr.as_ref()),
            ],
        )?;

        Ok(result.z()?)
    }

    // Request one or more permissions
    #[cfg(feature = "async")]
    pub fn request_async<'a>(
        &'a self,
        permissions: &[&'a Permission],
    ) -> impl Future<Output = Result<HashMap<String, bool>>> + 'a {
        let permissions_vec: Vec<Permission> = permissions.iter().map(|&p| p.clone()).collect();

        async move {
            let mut env = self.get_env()?;

            let sdk_version = env
                .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
                .i()?;
            if sdk_version < 23 {
                let mut result = HashMap::new();
                for p in permissions_vec {
                    result.insert(p.as_str().to_string(), true);
                }
                return Ok(result);
            }

            let (sender, receiver) = oneshot::channel();
            let sender_box = Box::new(sender);
            // Convert sender's Box to a raw pointer to pass to Java
            let callback_ptr = Box::into_raw(sender_box) as i64;

            let fragment_class = find_permission_fragment_class(&mut env, self.class_loader())?;
            let permissions_java_array = env.new_object_array(
                permissions_vec.len() as i32,
                "java/lang/String",
                JObject::null(),
            )?;

            for (i, p) in permissions_vec.iter().enumerate() {
                let p_jstr = env.new_string(p.as_str())?;
                env.set_object_array_element(&permissions_java_array, i as i32, &p_jstr)?;
            }

            env.call_static_method(
                fragment_class,
                "requestPermissions",
                "(Landroid/app/Activity;[Ljava/lang/String;J)V",
                &[
                    JValue::Object(self.activity()),
                    JValue::Object((&permissions_java_array).as_ref()),
                    JValue::Long(callback_ptr),
                ],
            )?;

            // Wait for Java callback result
            receiver.await.map_err(|_| Error::CallbackChannelDropped)?
        }
    }

    // Synchronous version of request using std::sync channels
    pub fn request(&self, permissions: &[&Permission]) -> Result<HashMap<String, bool>> {
        let permissions_vec: Vec<Permission> = permissions.iter().map(|&p| p.clone()).collect();

        let mut env = self.get_env()?;

        let sdk_version = env
            .get_static_field("android/os/Build$VERSION", "SDK_INT", "I")?
            .i()?;
        if sdk_version < 23 {
            let mut result = HashMap::new();
            for p in permissions_vec {
                result.insert(p.as_str().to_string(), true);
            }
            return Ok(result);
        }

        let (sender, receiver) = std::sync::mpsc::channel();
        let sender_box = Box::new(sender);
        // Convert sender's Box to a raw pointer to pass to Java
        // Using a flag in the upper bits to distinguish between sync and async senders
        let callback_ptr = (Box::into_raw(sender_box) as i64) | 0x8000000000000000u64 as i64;

        let fragment_class = find_permission_fragment_class(&mut env, self.class_loader())?;
        let permissions_java_array = env.new_object_array(
            permissions_vec.len() as i32,
            "java/lang/String",
            JObject::null(),
        )?;

        for (i, p) in permissions_vec.iter().enumerate() {
            let p_jstr = env.new_string(p.as_str())?;
            env.set_object_array_element(&permissions_java_array, i as i32, &p_jstr)?;
        }

        env.call_static_method(
            fragment_class,
            "requestPermissions",
            "(Landroid/app/Activity;[Ljava/lang/String;J)V",
            &[
                JValue::Object(self.activity()),
                JValue::Object((&permissions_java_array).as_ref()),
                JValue::Long(callback_ptr),
            ],
        )?;

        // Wait for Java callback result
        receiver.recv().map_err(|_| Error::CallbackChannelDropped)?
    }
}

fn load_dex_and_create_classloader(env: &mut JNIEnv, activity: &JObject) -> Result<GlobalRef> {
    let files_dir = env
        .call_method(activity, "getFilesDir", "()Ljava/io/File;", &[])?
        .l()?;
    let dex_internal_path_jstr: JString = env
        .call_method(&files_dir, "getAbsolutePath", "()Ljava/lang/String;", &[])?
        .l()?
        .into();
    let dex_internal_path: String = env.get_string(&dex_internal_path_jstr)?.into();
    let internal_dex_file_path = format!("{}/permission_manager.dex", dex_internal_path);

    if let Err(e) = std::fs::write(&internal_dex_file_path, DEX_BYTES) {
        return Err(Error::Io(e));
    }

    info!(
        "DEX file written from embedded bytes to: {}",
        internal_dex_file_path
    );

    let application_info = env
        .call_method(
            activity,
            "getApplicationInfo",
            "()Landroid/content/pm/ApplicationInfo;",
            &[],
        )?
        .l()?;
    let native_lib_dir_obj = env
        .get_field(&application_info, "nativeLibraryDir", "Ljava/lang/String;")?
        .l()?;
    let native_lib_dir_jstr: JString = native_lib_dir_obj.into();
    let native_lib_dir: String = env.get_string(&native_lib_dir_jstr)?.into();
    debug!("Found native library directory: {}", native_lib_dir);

    let cache_dir_obj = env
        .call_method(activity, "getCacheDir", "()Ljava/io/File;", &[])?
        .l()?;
    let cache_dir_path_obj = env
        .call_method(
            &cache_dir_obj,
            "getAbsolutePath",
            "()Ljava/lang/String;",
            &[],
        )?
        .l()?;
    let cache_dir_path_jstr: JString = cache_dir_path_obj.into();

    let dex_class_loader_class = env.find_class("dalvik/system/DexClassLoader")?;
    let parent_class_loader = env
        .call_method(activity, "getClassLoader", "()Ljava/lang/ClassLoader;", &[])?
        .l()?;

    let dex_loader = env.new_object(
        &dex_class_loader_class,
        "(Ljava/lang/String;Ljava/lang/String;Ljava/lang/String;Ljava/lang/ClassLoader;)V",
        &[
            JValue::Object(&env.new_string(internal_dex_file_path)?.into()),
            JValue::Object(&cache_dir_path_jstr),
            JValue::Object(&native_lib_dir_jstr),
            JValue::Object(&parent_class_loader),
        ],
    )?;

    debug!("DexClassLoader created successfully.");
    Ok(env.new_global_ref(dex_loader)?)
}

pub(crate) fn find_permission_fragment_class<'a>(
    env: &mut JNIEnv<'a>,
    loader: &JObject,
) -> Result<JClass<'a>> {
    let class_name = "com.mui.permission.PermissionFragment";
    let class_name_jstr = env.new_string(class_name)?;

    let loaded_class = env
        .call_method(
            loader,
            "loadClass",
            "(Ljava/lang/String;)Ljava/lang/Class;",
            &[JValue::Object(&class_name_jstr)],
        )?
        .l()?
        .into();

    Ok(loaded_class)
}
fn native_on_request_result(
    mut env: JNIEnv,
    _class: JClass,
    callback_ptr: i64,
    permissions: JObject,
    granted: JBooleanArray,
) {
    #[cfg(feature = "async")]
    use futures_channel::oneshot::Sender;
    use std::sync::mpsc::Sender as SyncSender;

    let mut results = HashMap::new();

    let permissions_array: JObjectArray = permissions.into();

    let granted_elements = unsafe {
        env.get_array_elements(&granted, jni::objects::ReleaseMode::NoCopyBack)
            .expect("Failed to get boolean array elements")
    };

    let num_permissions = env.get_array_length(&permissions_array).unwrap_or(0);

    for i in 0..num_permissions {
        let perm_jstring: JString = env
            .get_object_array_element(&permissions_array, i)
            .unwrap()
            .into();
        let perm_string: String = env.get_string(&perm_jstring).unwrap().into();

        let is_granted = granted_elements[i as usize] != jni::sys::JNI_FALSE;
        results.insert(perm_string, is_granted);
    }

    // Check if this is a sync or async callback by checking the flag bit
    if callback_ptr & 0x8000000000000000u64 as i64 != 0 {
        // This is a sync callback
        let sync_sender = unsafe {
            Box::from_raw(
                (callback_ptr & !(0x8000000000000000u64 as i64))
                    as *mut SyncSender<Result<HashMap<String, bool>>>,
            )
        };
        let _ = sync_sender.send(Ok(results));
    } else {
        #[cfg(feature = "async")]
        {
            // This is an async callback
            let async_sender = unsafe {
                Box::from_raw(callback_ptr as *mut Sender<Result<HashMap<String, bool>>>)
            };
            let _ = async_sender.send(Ok(results));
        }
    }
}
