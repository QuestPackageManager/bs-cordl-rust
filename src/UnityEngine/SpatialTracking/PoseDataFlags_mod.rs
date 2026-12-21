use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SpatialTracking+PoseDataFlags")]
cordl_type! {
    #[il2cpp("UnityEngine.SpatialTracking", "PoseDataFlags")]
    enum PoseDataFlags: i32 {
        NoData = 0i32,
        Position = 1i32,
        Rotation = 2i32,
    }
}
