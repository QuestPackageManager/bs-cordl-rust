use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+BatchCullingContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "BatchCullingContext", feature = "UnityEngine+Rendering+BatchCullingContext")]
    struct BatchCullingContext {
        fields {
            pub cullingPlanes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>,
            pub cullingSplits: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::CullingSplit>,
            pub lodParameters: crate::UnityEngine::Rendering::LODParameters,
            pub localToWorldMatrix: crate::UnityEngine::Matrix4x4,
            pub viewType: crate::UnityEngine::Rendering::BatchCullingViewType,
            pub projectionType: crate::UnityEngine::Rendering::BatchCullingProjectionType,
            pub cullingFlags: crate::UnityEngine::Rendering::BatchCullingFlags,
            pub viewID: crate::UnityEngine::Rendering::BatchPackedCullingViewID,
            pub cullingLayerMask: u32,
            pub sceneCullingMask: u64,
            pub splitExclusionMask: u16,
            pub isOrthographic: u8,
            pub receiverPlaneOffset: i32,
            pub receiverPlaneCount: i32,
            pub occlusionBuffer: crate::System::IntPtr,
        }
        methods {
            inst fn _ctor(inCullingPlanes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>, inCullingSplits: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::CullingSplit>, inLodParameters: crate::UnityEngine::Rendering::LODParameters, inLocalToWorldMatrix: crate::UnityEngine::Matrix4x4, inViewType: crate::UnityEngine::Rendering::BatchCullingViewType, inProjectionType: crate::UnityEngine::Rendering::BatchCullingProjectionType, inBatchCullingFlags: crate::UnityEngine::Rendering::BatchCullingFlags, inViewID: u64, inCullingLayerMask: u32, inSceneCullingMask: u64, inExclusionSplitMask: u8, inReceiverPlaneOffset: i32, inReceiverPlaneCount: i32, inOcclusionBuffer: crate::System::IntPtr) = ".ctor";
        }
    }
}
