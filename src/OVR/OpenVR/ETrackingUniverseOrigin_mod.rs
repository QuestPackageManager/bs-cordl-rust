use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVR+OpenVR+ETrackingUniverseOrigin")]
cordl_type! {
    #[il2cpp("OVR.OpenVR", "ETrackingUniverseOrigin")]
    enum ETrackingUniverseOrigin: i32 {
        TrackingUniverseRawAndUncalibrated = 2i32,
        TrackingUniverseSeated = 0i32,
        TrackingUniverseStanding = 1i32,
    }
}
