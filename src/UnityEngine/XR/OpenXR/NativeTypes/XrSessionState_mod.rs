use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrSessionState")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrSessionState")]
    enum XrSessionState: i32 {
        Exiting = 8i32,
        Focused = 5i32,
        Idle = 1i32,
        LossPending = 7i32,
        Ready = 2i32,
        Stopping = 6i32,
        Synchronized = 3i32,
        Unknown = 0i32,
        Visible = 4i32,
    }
}
