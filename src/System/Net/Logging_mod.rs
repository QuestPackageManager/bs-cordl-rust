use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Logging")]
cordl_type! {
    #[il2cpp("System.Net", "Logging", feature = "System+Net+Logging")]
    class Logging: __il::Il2CppObject {
        methods {
            static fn get_On() -> bool;
        }
    }
}
