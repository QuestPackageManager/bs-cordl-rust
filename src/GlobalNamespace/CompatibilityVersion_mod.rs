use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompatibilityVersion")]
cordl_type! {
    #[il2cpp("", "CompatibilityVersion", feature = "CompatibilityVersion")]
    class CompatibilityVersion: __il::Il2CppObject {
        methods {
            static fn Get() -> __il::Gc<__il::Il2CppString>;
            static fn Length() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
