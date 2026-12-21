use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+URPLightShadowCullingInfos")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "URPLightShadowCullingInfos", feature = "UnityEngine+Rendering+Universal+URPLightShadowCullingInfos")]
    struct URPLightShadowCullingInfos {
        fields {
            pub slices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::ShadowSliceData>,
            pub slicesValidMask: u32,
        }
        methods {
            inst fn IsSliceValid(i: i32) -> bool;
        }
    }
}
