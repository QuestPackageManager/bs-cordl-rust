use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Platform")]
cordl_type! {
    #[il2cpp("System", "Platform", feature = "System+Platform")]
    class Platform: __il::Il2CppObject {
        methods {
            static fn CheckOS();
            static fn get_IsAix() -> bool;
            static fn get_IsFreeBSD() -> bool;
            static fn get_IsIBMi() -> bool;
            static fn get_IsMacOS() -> bool;
            static fn get_IsOpenBSD() -> bool;
            static fn uname(buf: crate::System::IntPtr) -> i32;
        }
    }
}
