use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MonoEventInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "MonoEventInfo", feature = "System+Reflection+MonoEventInfo")]
    struct MonoEventInfo {
        fields {
            pub declaring_type: __il::Gc<crate::System::Type>,
            pub reflected_type: __il::Gc<crate::System::Type>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub add_method: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub remove_method: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub raise_method: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub attrs: crate::System::Reflection::EventAttributes,
            pub other_methods: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodInfo>>>,
        }
    }
}
