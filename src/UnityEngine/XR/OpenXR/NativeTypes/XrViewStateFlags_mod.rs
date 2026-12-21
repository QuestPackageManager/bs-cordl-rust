use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrViewStateFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrViewStateFlags")]
    enum XrViewStateFlags: i32 {
        None = 0i32,
        OrientationTracked = 4i32,
        OrientationValid = 1i32,
        PositionTracked = 8i32,
        PositionValid = 2i32,
    }
}
