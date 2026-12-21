use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+TrackingSpaceType")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "TrackingSpaceType")]
    enum TrackingSpaceType: i32 {
        RoomScale = 1i32,
        Stationary = 0i32,
    }
}
