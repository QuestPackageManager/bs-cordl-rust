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
            pub sqrMeshLodSelectionConstant: f32,
            pub sqrScreenRelativeMetric: f32,
            pub minScreenRelativeHeight: f32,
            pub isOrtho: bool,
            pub cullLightmappedShadowCasters: bool,
            pub maxLOD: i32,
            pub cullingLayerMask: u32,
            pub sceneCullingMask: u64,
            pub animateCrossFades: bool,
            pub frustumPlanePackets: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::FrustumPlaneCuller_PlanePacket4>,
            pub frustumSplitInfos: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::FrustumPlaneCuller_SplitInfo>,
            pub lightFacingFrustumPlanes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>,
            pub receiverSplitInfos: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ReceiverSphereCuller_SplitInfo>,
            pub worldToLightSpaceRotation: crate::Unity::Mathematics::float3x3,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData_ReadOnly,
            pub lodGroupCullingData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>,
            pub occlusionBuffer: crate::System::IntPtr,
            pub cameraInstanceData: crate::UnityEngine::Rendering::CPUPerCameraInstanceData_PerCameraInstanceDataArrays,
            pub rendererVisibilityMasks: crate::Unity::Collections::NativeArray_1<u8>,
            pub rendererMeshLodSettings: crate::Unity::Collections::NativeArray_1<u8>,
            pub rendererCrossFadeValues: crate::Unity::Collections::NativeArray_1<u8>,
        }
        consts {
            k_BatchSize: i32 = 32i32;
            k_InvalidCrossFadeAndLevel: u32 = 4294967295u32;
            k_LODFadeIsSpeedTree: u32 = 256u32;
            k_LODFadeOff: u32 = 255u32;
            k_LODFadeZeroPacked: u32 = 127u32;
            k_MeshLodCrossfadeActive: u32 = 64u32;
            k_MeshLodCrossfadeBits: u32 = 192u32;
            k_MeshLodCrossfadeSignBit: u32 = 128u32;
            k_SmallMeshTransitionWidth: f32 = 0.1f32;
            k_VisibilityMaskNotVisible: u32 = 0u32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+CullingJob+CrossFadeType")]
            pub CrossFadeType = crate::UnityEngine::Rendering::CullingJob_CrossFadeType;
        }
        methods {
            inst fn CalculateLODVisibility(instanceIndex: i32, sharedInstanceIndex: i32, instanceFlags: crate::UnityEngine::Rendering::InstanceFlags) -> u32;
            inst fn CalculateVisibilityMask(instanceIndex: i32, sharedInstanceIndex: i32, instanceFlags: crate::UnityEngine::Rendering::InstanceFlags) -> u32;
            inst fn ComputeMeshLODCrossfade(instanceIndex: i32, meshLodLevel: __il::ByRefMut<u32>) -> u32;
            inst fn ComputeMeshLODLevel(instanceIndex: i32, sharedInstanceIndex: i32) -> u32;
            inst fn EnforcePreviousFrameMeshLOD(instanceIndex: i32, meshLodLevel: __il::ByRefMut<u32>);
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
