use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+TraceLevel")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "TraceLevel")]
    enum TraceLevel: i32 {
        Error = 1i32,
        Info = 3i32,
        Off = 0i32,
        Verbose = 4i32,
        Warning = 2i32,
    }
}
