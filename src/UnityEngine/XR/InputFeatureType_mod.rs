use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+InputFeatureType")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "InputFeatureType")]
    enum InputFeatureType: u32 {
        Axis1D = 3u32,
        Axis2D = 4u32,
        Axis3D = 5u32,
        Binary = 1u32,
        Bone = 8u32,
        Custom = 0u32,
        DiscreteStates = 2u32,
        Eyes = 9u32,
        Hand = 7u32,
        Rotation = 6u32,
        kUnityXRInputFeatureTypeInvalid = 4294967295u32,
    }
}
