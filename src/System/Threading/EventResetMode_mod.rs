use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+EventResetMode")]
cordl_type! {
    #[il2cpp("System.Threading", "EventResetMode")]
    enum EventResetMode: i32 {
        AutoReset = 0i32,
        ManualReset = 1i32,
    }
}
