use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OccluderDepthPyramidConstants")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderDepthPyramidConstants", feature = "UnityEngine+Rendering+OccluderDepthPyramidConstants")]
    struct OccluderDepthPyramidConstants {
        fields {
            pub _InvViewProjMatrix: crate::UnityEngine::Rendering::OccluderDepthPyramidConstants___InvViewProjMatrix_e__FixedBuffer,
            pub _SilhouettePlanes: crate::UnityEngine::Rendering::OccluderDepthPyramidConstants___SilhouettePlanes_e__FixedBuffer,
            pub _SrcOffset: crate::UnityEngine::Rendering::OccluderDepthPyramidConstants___SrcOffset_e__FixedBuffer,
            pub _MipOffsetAndSize: crate::UnityEngine::Rendering::OccluderDepthPyramidConstants___MipOffsetAndSize_e__FixedBuffer,
            pub _OccluderMipLayoutSizeX: u32,
            pub _OccluderMipLayoutSizeY: u32,
            pub _OccluderDepthPyramidPad0: u32,
            pub _OccluderDepthPyramidPad1: u32,
            pub _SrcSliceIndices: u32,
            pub _DstSubviewIndices: u32,
            pub _MipCount: u32,
            pub _SilhouettePlaneCount: u32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+OccluderDepthPyramidConstants+__InvViewProjMatrix_e__FixedBuffer")]
            pub __InvViewProjMatrix_e__FixedBuffer = crate::UnityEngine::Rendering::OccluderDepthPyramidConstants___InvViewProjMatrix_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+OccluderDepthPyramidConstants+__MipOffsetAndSize_e__FixedBuffer")]
            pub __MipOffsetAndSize_e__FixedBuffer = crate::UnityEngine::Rendering::OccluderDepthPyramidConstants___MipOffsetAndSize_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+OccluderDepthPyramidConstants+__SilhouettePlanes_e__FixedBuffer")]
            pub __SilhouettePlanes_e__FixedBuffer = crate::UnityEngine::Rendering::OccluderDepthPyramidConstants___SilhouettePlanes_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Rendering+OccluderDepthPyramidConstants+__SrcOffset_e__FixedBuffer")]
            pub __SrcOffset_e__FixedBuffer = crate::UnityEngine::Rendering::OccluderDepthPyramidConstants___SrcOffset_e__FixedBuffer;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OccluderDepthPyramidConstants+__InvViewProjMatrix_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderDepthPyramidConstants/<_InvViewProjMatrix>e__FixedBuffer", feature = "UnityEngine+Rendering+OccluderDepthPyramidConstants+__InvViewProjMatrix_e__FixedBuffer")]
    struct OccluderDepthPyramidConstants___InvViewProjMatrix_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<380, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OccluderDepthPyramidConstants+__MipOffsetAndSize_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderDepthPyramidConstants/<_MipOffsetAndSize>e__FixedBuffer", feature = "UnityEngine+Rendering+OccluderDepthPyramidConstants+__MipOffsetAndSize_e__FixedBuffer")]
    struct OccluderDepthPyramidConstants___MipOffsetAndSize_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u32,
            __cordl_padding: crate::__cordl::Padding<76, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OccluderDepthPyramidConstants+__SilhouettePlanes_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderDepthPyramidConstants/<_SilhouettePlanes>e__FixedBuffer", feature = "UnityEngine+Rendering+OccluderDepthPyramidConstants+__SilhouettePlanes_e__FixedBuffer")]
    struct OccluderDepthPyramidConstants___SilhouettePlanes_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: f32,
            __cordl_padding: crate::__cordl::Padding<92, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+OccluderDepthPyramidConstants+__SrcOffset_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OccluderDepthPyramidConstants/<_SrcOffset>e__FixedBuffer", feature = "UnityEngine+Rendering+OccluderDepthPyramidConstants+__SrcOffset_e__FixedBuffer")]
    struct OccluderDepthPyramidConstants___SrcOffset_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u32,
            __cordl_padding: crate::__cordl::Padding<92, u8>,
        }
    }
}
