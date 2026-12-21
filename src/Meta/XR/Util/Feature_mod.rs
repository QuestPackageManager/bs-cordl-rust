use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+Util+Feature")]
cordl_type! {
    #[il2cpp("Meta.XR.Util", "Feature")]
    enum Feature: i32 {
        Anchors = 0i32,
        BodyTracking = 1i32,
        EyeTracking = 2i32,
        FaceTracking = 3i32,
        Hands = 4i32,
        Interaction = 5i32,
        Passthrough = 6i32,
        Scene = 7i32,
        TrackedKeyboard = 8i32,
        VirtualKeyboard = 9i32,
    }
}
