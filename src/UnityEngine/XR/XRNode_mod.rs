use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+XRNode")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "XRNode")]
    enum XRNode: i32 {
        CenterEye = 2i32,
        GameController = 6i32,
        HardwareTracker = 8i32,
        Head = 3i32,
        LeftEye = 0i32,
        LeftHand = 4i32,
        RightEye = 1i32,
        RightHand = 5i32,
        TrackingReference = 7i32,
    }
}
