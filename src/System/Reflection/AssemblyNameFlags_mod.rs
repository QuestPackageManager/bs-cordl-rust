use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Reflection+AssemblyNameFlags")]
cordl_type! {
    #[il2cpp("System.Reflection", "AssemblyNameFlags")]
    enum AssemblyNameFlags: i32 {
        EnableJITcompileOptimizer = 16384i32,
        EnableJITcompileTracking = 32768i32,
        None = 0i32,
        PublicKey = 1i32,
        Retargetable = 256i32,
    }
}
