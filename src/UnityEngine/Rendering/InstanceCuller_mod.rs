use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCuller")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCuller", feature = "UnityEngine+Rendering+InstanceCuller")]
    struct InstanceCuller {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_CompactedVisibilityMasks: crate::UnityEngine::Rendering::ParallelBitArray,
            pub m_CompactedVisibilityMasksJobsHandle: crate::Unity::Jobs::JobHandle,
            pub m_IndirectStorage: crate::UnityEngine::Rendering::IndirectBufferContextStorage,
            pub m_OcclusionTestShader: crate::UnityEngine::Rendering::OcclusionTestComputeShader,
            pub m_ResetDrawArgsKernel: i32,
            pub m_CopyInstancesKernel: i32,
            pub m_CullInstancesKernel: i32,
            pub m_DebugStats: __il::Gc<crate::UnityEngine::Rendering::DebugRendererBatcherStats>,
            pub m_SplitDebugArray: crate::UnityEngine::Rendering::InstanceCullerSplitDebugArray,
            pub m_OcclusionEventDebugArray: crate::UnityEngine::Rendering::InstanceOcclusionEventDebugArray,
            pub m_ProfilingSampleInstanceOcclusionTest: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_ShaderVariables: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceOcclusionCullerShaderVariables>,
            pub m_ConstantBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_CommandBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+InstanceCuller+InstanceOcclusionTestPassData")]
            pub InstanceOcclusionTestPassData = crate::UnityEngine::Rendering::InstanceCuller_InstanceOcclusionTestPassData;
            #[cfg(feature = "UnityEngine+Rendering+InstanceCuller+SetupCullingJobInput")]
            pub SetupCullingJobInput = crate::UnityEngine::Rendering::InstanceCuller_SetupCullingJobInput;
            #[cfg(feature = "UnityEngine+Rendering+InstanceCuller+ShaderIDs")]
            pub ShaderIDs = crate::UnityEngine::Rendering::InstanceCuller_ShaderIDs;
        }
        methods {
            inst fn AddOcclusionCullingDispatch(cmd: __il::Gc<crate::UnityEngine::Rendering::ComputeCommandBuffer>, settings: __il::ByRef<crate::UnityEngine::Rendering::OcclusionCullingSettings>, subviewSettings: __il::ByRef<crate::UnityEngine::Rendering::InstanceOcclusionTestSubviewSettings>, bufferHandles: __il::ByRef<crate::UnityEngine::Rendering::IndirectBufferContextHandles>, occluderHandles: __il::ByRef<crate::UnityEngine::Rendering::OccluderHandles>, batchersContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>);
            inst fn ComputeWorstCaseDrawCommandCount(cc: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingContext>, binningConfig: crate::UnityEngine::Rendering::BinningConfig, drawInstanceData: __il::Gc<crate::UnityEngine::Rendering::CPUDrawInstanceData>, crossFadedRendererCount: i32) -> i32;
            inst fn CreateCompactedVisibilityMaskJob(instanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly>, rendererVisibilityMasks: crate::Unity::Collections::NativeArray_1<u8>, cullingJobHandle: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle;
            inst fn CreateCullJobTree(cc: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingContext>, cullingOutput: crate::UnityEngine::Rendering::BatchCullingOutput, instanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly>, sharedInstanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUSharedInstanceData_ReadOnly>, instanceDataBuffer: __il::ByRef<crate::UnityEngine::Rendering::GPUInstanceDataBuffer_ReadOnly>, lodGroupCullingData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>, drawInstanceData: __il::Gc<crate::UnityEngine::Rendering::CPUDrawInstanceData>, batchIDs: crate::Unity::Collections::NativeParallelHashMap_2<u32, crate::UnityEngine::Rendering::BatchID>, crossFadedRendererCount: i32, smallMeshScreenPercentage: f32, occlusionCullingCommon: __il::Gc<crate::UnityEngine::Rendering::OcclusionCullingCommon>) -> crate::Unity::Jobs::JobHandle;
            inst fn CreateFrustumCullingJob(cc: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingContext>, instanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly>, sharedInstanceData: __il::ByRef<crate::UnityEngine::Rendering::CPUSharedInstanceData_ReadOnly>, lodGroupCullingData: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>, binningConfig: __il::ByRef<crate::UnityEngine::Rendering::BinningConfig>, smallMeshScreenPercentage: f32, occlusionCullingCommon: __il::Gc<crate::UnityEngine::Rendering::OcclusionCullingCommon>, rendererVisibilityMasks: crate::Unity::Collections::NativeArray_1<u8>, rendererCrossFadeValues: crate::Unity::Collections::NativeArray_1<u8>) -> crate::Unity::Jobs::JobHandle;
            inst fn Dispose();
            inst fn DisposeCompactVisibilityMasks();
            inst fn DisposeSceneViewHiddenBits();
            inst fn EnsureValidOcclusionTestResults(viewInstanceID: i32);
            inst fn FlushDebugCounters();
            inst fn GetCompactedVisibilityMasks(syncCullingJobs: bool) -> crate::UnityEngine::Rendering::ParallelBitArray;
            inst fn Init(resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>, debugStats: __il::Gc<crate::UnityEngine::Rendering::DebugRendererBatcherStats>);
            inst fn InstanceOccludersUpdated(viewInstanceID: i32, subviewMask: i32, batchersContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>);
            inst fn InstanceOcclusionTest(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, settings: __il::ByRef<crate::UnityEngine::Rendering::OcclusionCullingSettings>, subviewOcclusionTests: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::SubviewOcclusionTest>, batchersContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>);
            inst fn OnBeginCameraRendering(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnBeginSceneViewCameraRendering();
            inst fn OnEndCameraRendering(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnEndSceneViewCameraRendering();
            inst fn UpdateFrame();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCuller+InstanceOcclusionTestPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCuller/InstanceOcclusionTestPassData", feature = "UnityEngine+Rendering+InstanceCuller+InstanceOcclusionTestPassData")]
    class InstanceCuller_InstanceOcclusionTestPassData: __il::Il2CppObject {
        fields {
            pub settings: crate::UnityEngine::Rendering::OcclusionCullingSettings,
            pub subviewSettings: crate::UnityEngine::Rendering::InstanceOcclusionTestSubviewSettings,
            pub occluderHandles: crate::UnityEngine::Rendering::OccluderHandles,
            pub bufferHandles: crate::UnityEngine::Rendering::IndirectBufferContextHandles,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCuller+SetupCullingJobInput")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCuller/SetupCullingJobInput", feature = "UnityEngine+Rendering+InstanceCuller+SetupCullingJobInput")]
    struct InstanceCuller_SetupCullingJobInput {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub lodBias: f32,
            pub context: __il::Gc<__il::Il2CppObject>,
            pub receiverPlanes: __il::Gc<__il::Il2CppObject>,
            pub receiverSphereCuller: __il::Gc<__il::Il2CppObject>,
            pub frustumPlaneCuller: __il::Gc<__il::Il2CppObject>,
            pub screenRelativeMetric: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCuller+ShaderIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCuller/ShaderIDs", feature = "UnityEngine+Rendering+InstanceCuller+ShaderIDs")]
    class InstanceCuller_ShaderIDs: __il::Il2CppObject {}
}
