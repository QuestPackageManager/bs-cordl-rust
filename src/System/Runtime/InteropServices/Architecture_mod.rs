use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+Architecture")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "Architecture")]
    enum Architecture: i32 {
        Arm = 2i32,
        Arm64 = 3i32,
        X64 = 1i32,
        X86 = 0i32,
    }
}
