use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Diagnostics+TraceEventType")]
cordl_type! {
    #[il2cpp("System.Diagnostics", "TraceEventType")]
    enum TraceEventType: i32 {
        Critical = 1i32,
        Error = 2i32,
        Information = 8i32,
        Resume = 2048i32,
        Start = 256i32,
        Stop = 512i32,
        Suspend = 1024i32,
        Transfer = 4096i32,
        Verbose = 16i32,
        Warning = 4i32,
    }
}
