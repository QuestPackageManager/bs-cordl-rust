use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupData", feature = "UnityEngine+Rendering+LODGroupData")]
    struct LODGroupData {
        fields {
            pub valid: bool,
            pub lodCount: i32,
            pub rendererCount: i32,
            pub screenRelativeTransitionHeights: crate::UnityEngine::Rendering::LODGroupData__screenRelativeTransitionHeights_e__FixedBuffer,
            pub fadeTransitionWidth: crate::UnityEngine::Rendering::LODGroupData__fadeTransitionWidth_e__FixedBuffer,
        }
        consts {
            k_MaxLODLevelsCount: i32 = 8i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+LODGroupData+_fadeTransitionWidth_e__FixedBuffer")]
            pub _fadeTransitionWidth_e__FixedBuffer = crate::UnityEngine::Rendering::LODGroupData__fadeTransitionWidth_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+LODGroupData+_screenRelativeTransitionHeights_e__FixedBuffer")]
            pub _screenRelativeTransitionHeights_e__FixedBuffer = crate::UnityEngine::Rendering::LODGroupData__screenRelativeTransitionHeights_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupData+_fadeTransitionWidth_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupData/<fadeTransitionWidth>e__FixedBuffer", feature = "UnityEngine+Rendering+LODGroupData+_fadeTransitionWidth_e__FixedBuffer")]
    struct LODGroupData__fadeTransitionWidth_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<28, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupData+_screenRelativeTransitionHeights_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupData/<screenRelativeTransitionHeights>e__FixedBuffer", feature = "UnityEngine+Rendering+LODGroupData+_screenRelativeTransitionHeights_e__FixedBuffer")]
    struct LODGroupData__screenRelativeTransitionHeights_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<28, u8>,
        }
    }
}
