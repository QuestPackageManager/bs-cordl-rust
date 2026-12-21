use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+WaitTimeoutMode")]
cordl_type! {
    #[il2cpp("UnityEngine", "WaitTimeoutMode")]
    enum WaitTimeoutMode: i32 {
        InGameTime = 1i32,
        Realtime = 0i32,
    }
}
