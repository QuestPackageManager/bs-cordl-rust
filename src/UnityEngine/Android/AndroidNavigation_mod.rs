use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidNavigation")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidNavigation")]
    enum AndroidNavigation: i32 {
        Dpad = 2i32,
        NoNav = 1i32,
        TrackBall = 3i32,
        Undefined = 0i32,
        Wheel = 4i32,
    }
}
