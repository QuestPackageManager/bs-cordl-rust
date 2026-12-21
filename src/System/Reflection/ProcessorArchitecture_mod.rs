use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+ProcessorArchitecture")]
cordl_type! {
    #[il2cpp("System.Reflection", "ProcessorArchitecture")]
    enum ProcessorArchitecture: i32 {
        Amd64 = 4i32,
        Arm = 5i32,
        IA64 = 3i32,
        MSIL = 1i32,
        None = 0i32,
        X86 = 2i32,
    }
}
