use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CullingJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CullingJob", feature = "UnityEngine+Rendering+CullingJob")]
    struct CullingJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub binningConfig: crate::UnityEngine::Rendering::BinningConfig,
            pub viewType: crate::UnityEngine::Rendering::BatchCullingViewType,
            pub cameraPosition: crate::Unity::Mathematics::float3,
            pub sqrScreenRelativeMetric: f32,
            pub minScreenRelativeHeight: f32,
            pub isOrtho: bool,
            pub cullLightmappedShadowCasters: bool,
            pub maxLOD: i32,
            pub cullingLayerMask: u32,
            pub sceneCullingMask: u64,
            pub frustumPlanePackets: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::FrustumPlaneCuller_PlanePacket4>,
            pub frustumSplitInfos: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::FrustumPlaneCuller_SplitInfo>,
            pub lightFacingFrustumPlanes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>,
            pub receiverSplitInfos: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ReceiverSphereCuller_SplitInfo>,
            pub worldToLightSpaceRotation: crate::Unity::Mathematics::float3x3,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData_ReadOnly,
            pub lodGroupCullingData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>,
            pub occlusionBuffer: crate::System::IntPtr,
            pub rendererVisibilityMasks: crate::Unity::Collections::NativeArray_1<u8>,
            pub rendererCrossFadeValues: crate::Unity::Collections::NativeArray_1<u8>,
        }
        consts {
            k_BatchSize: i32 = 32i32;
            k_LODFadeZeroPacked: u32 = 127u32;
            k_LODPercentFullyVisible: f32 = 1f32;
            k_LODPercentInvisible: f32 = 0f32;
            k_LODPercentSpeedTree: f32 = 2f32;
            k_SmallMeshTransitionWidth: f32 = 0.1f32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+CullingJob+CrossFadeType")]
            pub CrossFadeType = crate::UnityEngine::Rendering::CullingJob_CrossFadeType;
        }
        methods {
            inst fn CalculateLODVisibility(instanceIndex: i32, sharedInstanceIndex: i32, instanceFlags: crate::UnityEngine::Rendering::InstanceFlags) -> f32;
            inst fn CalculateVisibilityMask(instanceIndex: i32, sharedInstanceIndex: i32, instanceFlags: crate::UnityEngine::Rendering::InstanceFlags) -> u32;
            inst fn Execute(instanceIndex: i32);
            static fn PackFloatToUint8(percent: f32) -> u32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+CullingJob+CrossFadeType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "CullingJob/CrossFadeType")]
    enum CullingJob_CrossFadeType: i32 {
        kCrossFadeIn = 2i32,
        kCrossFadeOut = 1i32,
        kDisabled = 0i32,
        kVisible = 3i32,
    }
}
