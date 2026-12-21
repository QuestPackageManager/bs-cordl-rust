use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+AppDomainSetup")]
cordl_type! {
    #[il2cpp("System", "AppDomainSetup", feature = "System+AppDomainSetup")]
    class AppDomainSetup: __il::Il2CppObject {
        fields {
            pub application_base: __il::Gc<__il::Il2CppString>,
            pub application_name: __il::Gc<__il::Il2CppString>,
            pub cache_path: __il::Gc<__il::Il2CppString>,
            pub configuration_file: __il::Gc<__il::Il2CppString>,
            pub dynamic_base: __il::Gc<__il::Il2CppString>,
            pub license_file: __il::Gc<__il::Il2CppString>,
            pub private_bin_path: __il::Gc<__il::Il2CppString>,
            pub private_bin_path_probe: __il::Gc<__il::Il2CppString>,
            pub shadow_copy_directories: __il::Gc<__il::Il2CppString>,
            pub shadow_copy_files: __il::Gc<__il::Il2CppString>,
            pub publisher_policy: bool,
            pub path_changed: bool,
            pub loader_optimization: i32,
            pub disallow_binding_redirects: bool,
            pub disallow_code_downloads: bool,
            pub _activationArguments: __il::Gc<__il::Il2CppObject>,
            pub domain_initializer: __il::Gc<__il::Il2CppObject>,
            pub application_trust: __il::Gc<__il::Il2CppObject>,
            pub domain_initializer_args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub disallow_appbase_probe: bool,
            pub configuration_bytes: __il::Gc<__il::Il2CppArray<u8>>,
            pub serialized_non_primitives: __il::Gc<__il::Il2CppArray<u8>>,
            pub manager_assembly: __il::Gc<__il::Il2CppString>,
            pub manager_type: __il::Gc<__il::Il2CppString>,
            pub partial_visible_assemblies: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _TargetFrameworkName_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
