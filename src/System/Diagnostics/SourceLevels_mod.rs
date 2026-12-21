use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+SourceLevels")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "SourceLevels")]
    enum SourceLevels: i32 {
        ActivityTracing = 65280i32,
        All = -1i32,
        Critical = 1i32,
        Error = 3i32,
        Information = 15i32,
        Off = 0i32,
        Verbose = 31i32,
        Warning = 7i32,
    }
}
