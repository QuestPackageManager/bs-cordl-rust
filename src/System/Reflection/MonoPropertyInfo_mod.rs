use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+MonoPropertyInfo")]
cordl_type! {
    #[il2cpp("System.Reflection", "MonoPropertyInfo", feature = "System+Reflection+MonoPropertyInfo")]
    struct MonoPropertyInfo {
        fields {
            pub parent: __il::Gc<crate::System::Type>,
            pub declaring_type: __il::Gc<crate::System::Type>,
            pub name: __il::Gc<__il::Il2CppString>,
            pub get_method: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub set_method: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub attrs: crate::System::Reflection::PropertyAttributes,
        }
    }
}
