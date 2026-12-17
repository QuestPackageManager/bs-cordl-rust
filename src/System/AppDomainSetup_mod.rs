#[cfg(feature = "cordl_class_System+AppDomainSetup")]
#[repr(C)]
#[cfg_attr(feature = "derive_Debug", derive(Debug))]
pub struct AppDomainSetup {
    __cordl_parent: quest_hook::libil2cpp::Il2CppObject,
    pub application_base: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub application_name: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub cache_path: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub configuration_file: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub dynamic_base: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub license_file: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub private_bin_path: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub private_bin_path_probe: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub shadow_copy_directories: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub shadow_copy_files: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub publisher_policy: bool,
    pub path_changed: bool,
    pub loader_optimization: i32,
    pub disallow_binding_redirects: bool,
    pub disallow_code_downloads: bool,
    pub _activationArguments: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    pub domain_initializer: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    pub application_trust: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppObject>,
    pub domain_initializer_args: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        >,
    >,
    pub disallow_appbase_probe: bool,
    pub configuration_bytes: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u8>>,
    pub serialized_non_primitives:
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppArray<u8>>,
    pub manager_assembly: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub manager_type: quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
    pub partial_visible_assemblies: quest_hook::libil2cpp::Gc<
        quest_hook::libil2cpp::Il2CppArray<
            quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
        >,
    >,
    pub _TargetFrameworkName_k__BackingField:
        quest_hook::libil2cpp::Gc<quest_hook::libil2cpp::Il2CppString>,
}
#[cfg(feature = "cordl_class_System+AppDomainSetup")]
unsafe impl quest_hook::libil2cpp::Type for crate::System::AppDomainSetup {
    type Held<'a> = ::std::option::Option<&'a mut Self>;
    type HeldRaw = *mut Self;
    const NAMESPACE: &'static str = "System";
    const CLASS_NAME: &'static str = "AppDomainSetup";
    fn class() -> &'static quest_hook::libil2cpp::Il2CppClass {
        static CLASS: ::std::sync::OnceLock<&'static quest_hook::libil2cpp::Il2CppClass> =
            ::std::sync::OnceLock::new();
        CLASS.get_or_init(|| {
            quest_hook::libil2cpp::Il2CppClass::find("System", "AppDomainSetup")
                .unwrap_or_else(|| panic!("Class {}.{} not found", "System", "AppDomainSetup"))
        })
    }
    fn matches_reference_argument(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        ty.class()
            .is_assignable_from(<Self as quest_hook::libil2cpp::Type>::class())
    }
    fn matches_value_argument(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
    fn matches_reference_parameter(ty: &quest_hook::libil2cpp::Il2CppType) -> bool {
        <Self as quest_hook::libil2cpp::Type>::class().is_assignable_from(ty.class())
    }
    fn matches_value_parameter(_: &quest_hook::libil2cpp::Il2CppType) -> bool {
        false
    }
}
#[cfg(feature = "System+AppDomainSetup")]
impl std::ops::Deref for crate::System::AppDomainSetup {
    type Target = quest_hook::libil2cpp::Il2CppObject;
    fn deref(&self) -> &<Self as std::ops::Deref>::Target {
        unsafe { &self.__cordl_parent }
    }
}
#[cfg(feature = "System+AppDomainSetup")]
impl std::ops::DerefMut for crate::System::AppDomainSetup {
    fn deref_mut(&mut self) -> &mut <Self as std::ops::Deref>::Target {
        unsafe { &mut self.__cordl_parent }
    }
}
#[cfg(feature = "System+AppDomainSetup")]
impl crate::System::AppDomainSetup {
    pub fn New() -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Gc<Self>> {
        let __cordl_object: &mut Self =
            <Self as quest_hook::libil2cpp::Type>::class().instantiate();
        let __cordl_ctor = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                <Self as quest_hook::libil2cpp::Type>::class()
                    .find_method::<(), (), (), 0usize>(".ctor")
                    .unwrap_or_else(|e| {
                        panic!(
                            "no matching constructor found for {}(...) Cause: {e:?}",
                            <Self as quest_hook::libil2cpp::Type>::class()
                        )
                    })
            })
        };
        let _cordl_ctor_ret: () =
            unsafe { __cordl_ctor.invoke_unchecked(&mut *__cordl_object, ())? };
        Ok(__cordl_object.into())
    }
    pub fn _ctor(&mut self) -> quest_hook::libil2cpp::Result<quest_hook::libil2cpp::Void> {
        let cordl_method_info: &'static quest_hook::libil2cpp::MethodInfo = {
            static METHOD: std::sync::OnceLock<&'static quest_hook::libil2cpp::MethodInfo> =
                std::sync::OnceLock::new();
            *METHOD.get_or_init(|| {
                let __cordl_base_method: &'static quest_hook::libil2cpp::MethodInfo =
                    <Self as quest_hook::libil2cpp::Type>::class()
                        .find_method::<(), (), quest_hook::libil2cpp::Void, 0usize>(".ctor")
                        .unwrap_or_else(|e| {
                            panic!(
                                "no matching methods found for non-void {}.{}({}) Cause: {e:?}",
                                <Self as quest_hook::libil2cpp::Type>::class(),
                                ".ctor",
                                0usize
                            )
                        });
                __cordl_base_method
            })
        };
        let __cordl_ret: quest_hook::libil2cpp::Void =
            unsafe { cordl_method_info.invoke_unchecked(self, ())? };
        Ok(__cordl_ret.into())
    }
}
#[cfg(feature = "cordl_class_System+AppDomainSetup")]
impl AsRef<quest_hook::libil2cpp::Il2CppObject> for crate::System::AppDomainSetup {
    fn as_ref(&self) -> &quest_hook::libil2cpp::Il2CppObject {
        AsRef::<quest_hook::libil2cpp::Il2CppObject>::as_ref(&self.__cordl_parent)
    }
}
#[cfg(feature = "cordl_class_System+AppDomainSetup")]
impl AsMut<quest_hook::libil2cpp::Il2CppObject> for crate::System::AppDomainSetup {
    fn as_mut(&mut self) -> &mut quest_hook::libil2cpp::Il2CppObject {
        AsMut::<quest_hook::libil2cpp::Il2CppObject>::as_mut(&mut self.__cordl_parent)
    }
}
