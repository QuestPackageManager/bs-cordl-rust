use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+MonoTypeInfo")]
cordl_type! {
    #[il2cpp("System", "MonoTypeInfo", feature = "System+MonoTypeInfo")]
    class MonoTypeInfo: __il::Il2CppObject {
        fields {
            pub full_name: __il::Gc<__il::Il2CppString>,
            pub default_ctor: __il::Gc<crate::System::Reflection::RuntimeConstructorInfo>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
