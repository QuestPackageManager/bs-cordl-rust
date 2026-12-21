use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+TraceEventOpcode")]
cordl_type! {
    #[il2cpp("System.Runtime", "TraceEventOpcode")]
    enum TraceEventOpcode: i32 {
        Info = 0i32,
        Receive = 240i32,
        Reply = 6i32,
        Resume = 7i32,
        Send = 9i32,
        Start = 1i32,
        Stop = 2i32,
        Suspend = 8i32,
    }
}
