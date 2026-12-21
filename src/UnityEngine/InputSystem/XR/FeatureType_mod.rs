use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+FeatureType")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR", "FeatureType")]
    enum FeatureType: i32 {
        Axis1D = 3i32,
        Axis2D = 4i32,
        Axis3D = 5i32,
        Binary = 1i32,
        Bone = 8i32,
        Custom = 0i32,
        DiscreteStates = 2i32,
        Eyes = 9i32,
        Hand = 7i32,
        Rotation = 6i32,
    }
}
