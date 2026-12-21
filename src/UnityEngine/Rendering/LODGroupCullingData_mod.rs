use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LODGroupCullingData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupCullingData", feature = "UnityEngine+Rendering+LODGroupCullingData")]
    struct LODGroupCullingData {
        fields {
            pub worldSpaceReferencePoint: crate::Unity::Mathematics::float3,
            pub lodCount: i32,
            pub sqrDistances: crate::UnityEngine::Rendering::LODGroupCullingData__sqrDistances_e__FixedBuffer,
            pub transitionDistances: crate::UnityEngine::Rendering::LODGroupCullingData__transitionDistances_e__FixedBuffer,
            pub worldSpaceSize: f32,
            pub percentageFlags: crate::UnityEngine::Rendering::LODGroupCullingData__percentageFlags_e__FixedBuffer,
            pub forceLODMask: u8,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+LODGroupCullingData+_percentageFlags_e__FixedBuffer")]
            pub _percentageFlags_e__FixedBuffer = crate::UnityEngine::Rendering::LODGroupCullingData__percentageFlags_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+LODGroupCullingData+_sqrDistances_e__FixedBuffer")]
            pub _sqrDistances_e__FixedBuffer = crate::UnityEngine::Rendering::LODGroupCullingData__sqrDistances_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+LODGroupCullingData+_transitionDistances_e__FixedBuffer")]
            pub _transitionDistances_e__FixedBuffer = crate::UnityEngine::Rendering::LODGroupCullingData__transitionDistances_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupCullingData+_percentageFlags_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupCullingData/<percentageFlags>e__FixedBuffer", feature = "UnityEngine+Rendering+LODGroupCullingData+_percentageFlags_e__FixedBuffer")]
    struct LODGroupCullingData__percentageFlags_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: bool,
            __cordl_padding: crate::__cordl::Padding<7, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupCullingData+_sqrDistances_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupCullingData/<sqrDistances>e__FixedBuffer", feature = "UnityEngine+Rendering+LODGroupCullingData+_sqrDistances_e__FixedBuffer")]
    struct LODGroupCullingData__sqrDistances_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<28, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+LODGroupCullingData+_transitionDistances_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LODGroupCullingData/<transitionDistances>e__FixedBuffer", feature = "UnityEngine+Rendering+LODGroupCullingData+_transitionDistances_e__FixedBuffer")]
    struct LODGroupCullingData__transitionDistances_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<28, u8>,
        }
    }
}
