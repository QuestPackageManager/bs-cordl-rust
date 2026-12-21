use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+PlatformHelper")]
cordl_type! {
    #[il2cpp("System.Threading", "PlatformHelper", feature = "System+Threading+PlatformHelper")]
    class PlatformHelper: __il::Il2CppObject {
        methods {
            static fn get_ProcessorCount() -> i32;
        }
    }
}
