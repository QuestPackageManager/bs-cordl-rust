use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+LocalAppContext")]
cordl_type! {
    #[il2cpp("System", "LocalAppContext", feature = "System+LocalAppContext")]
    class LocalAppContext: __il::Il2CppObject {
        methods {
            static fn GetCachedSwitchValue(switchName: __il::Gc<__il::Il2CppString>, switchValue: __il::ByRefMut<i32>) -> bool;
            static fn GetCachedSwitchValueInternal(switchName: __il::Gc<__il::Il2CppString>, switchValue: __il::ByRefMut<i32>) -> bool;
            static fn get_DisableCaching() -> bool;
        }
    }
}
