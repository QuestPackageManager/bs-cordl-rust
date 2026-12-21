use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+CallingConvention")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "CallingConvention")]
    enum CallingConvention: i32 {
        Cdecl = 2i32,
        FastCall = 5i32,
        StdCall = 3i32,
        ThisCall = 4i32,
        Winapi = 1i32,
    }
}
