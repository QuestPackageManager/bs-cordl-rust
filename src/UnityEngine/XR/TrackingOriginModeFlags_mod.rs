use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+TrackingOriginModeFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "TrackingOriginModeFlags")]
    enum TrackingOriginModeFlags: i32 {
        Device = 1i32,
        Floor = 2i32,
        TrackingReference = 4i32,
        Unbounded = 8i32,
        Unknown = 0i32,
    }
}
