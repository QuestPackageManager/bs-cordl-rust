use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+DllImportSearchPath")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "DllImportSearchPath")]
    enum DllImportSearchPath: i32 {
        ApplicationDirectory = 512i32,
        AssemblyDirectory = 2i32,
        LegacyBehavior = 0i32,
        SafeDirectories = 4096i32,
        System32 = 2048i32,
        UseDllDirectoryForDependencies = 256i32,
        UserDirectories = 1024i32,
    }
}
