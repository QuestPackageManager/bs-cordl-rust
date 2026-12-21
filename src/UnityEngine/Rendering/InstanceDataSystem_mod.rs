use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem", feature = "UnityEngine+Rendering+InstanceDataSystem")]
    class InstanceDataSystem: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_InstanceAllocators: crate::UnityEngine::Rendering::InstanceAllocators,
            pub m_SharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
            pub m_InstanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub m_RendererGroupInstanceMultiHash: crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>,
            pub m_TransformUpdateCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_WindDataUpdateCS: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_TransformInitKernel: i32,
            pub m_TransformUpdateKernel: i32,
            pub m_MotionUpdateKernel: i32,
            pub m_ProbeUpdateKernel: i32,
            pub m_LODUpdateKernel: i32,
            pub m_WindDataCopyHistoryKernel: i32,
            pub m_UpdateIndexQueueBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_ProbeUpdateDataQueueBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_ProbeOcclusionUpdateDataQueueBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_TransformUpdateDataQueueBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_BoundingSpheresUpdateDataQueueBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
            pub m_EnableBoundingSpheres: bool,
            pub m_ScratchWindParamAddressArray: __il::Gc<__il::Il2CppArray<i32>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+CalculateInterpolatedLightAndOcclusionProbesBatchJob")]
            pub CalculateInterpolatedLightAndOcclusionProbesBatchJob = crate::UnityEngine::Rendering::InstanceDataSystem_CalculateInterpolatedLightAndOcclusionProbesBatchJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+CollectInstancesLODGroupsAndMasksJob")]
            pub CollectInstancesLODGroupsAndMasksJob = crate::UnityEngine::Rendering::InstanceDataSystem_CollectInstancesLODGroupsAndMasksJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+ComputeInstancesOffsetAndResizeInstancesArrayJob")]
            pub ComputeInstancesOffsetAndResizeInstancesArrayJob = crate::UnityEngine::Rendering::InstanceDataSystem_ComputeInstancesOffsetAndResizeInstancesArrayJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+FreeInstancesJob")]
            pub FreeInstancesJob = crate::UnityEngine::Rendering::InstanceDataSystem_FreeInstancesJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+FreeRendererGroupInstancesJob")]
            pub FreeRendererGroupInstancesJob = crate::UnityEngine::Rendering::InstanceDataSystem_FreeRendererGroupInstancesJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+GetVisibleNonProcessedTreeInstancesJob")]
            pub GetVisibleNonProcessedTreeInstancesJob = crate::UnityEngine::Rendering::InstanceDataSystem_GetVisibleNonProcessedTreeInstancesJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+InstanceTransformUpdateIDs")]
            pub InstanceTransformUpdateIDs = crate::UnityEngine::Rendering::InstanceDataSystem_InstanceTransformUpdateIDs;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+InstanceWindDataUpdateIDs")]
            pub InstanceWindDataUpdateIDs = crate::UnityEngine::Rendering::InstanceDataSystem_InstanceWindDataUpdateIDs;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+MotionUpdateJob")]
            pub MotionUpdateJob = crate::UnityEngine::Rendering::InstanceDataSystem_MotionUpdateJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+ProbesUpdateJob")]
            pub ProbesUpdateJob = crate::UnityEngine::Rendering::InstanceDataSystem_ProbesUpdateJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+QueryRendererGroupInstancesCountJob")]
            pub QueryRendererGroupInstancesCountJob = crate::UnityEngine::Rendering::InstanceDataSystem_QueryRendererGroupInstancesCountJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+QueryRendererGroupInstancesJob")]
            pub QueryRendererGroupInstancesJob = crate::UnityEngine::Rendering::InstanceDataSystem_QueryRendererGroupInstancesJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+QueryRendererGroupInstancesMultiJob")]
            pub QueryRendererGroupInstancesMultiJob = crate::UnityEngine::Rendering::InstanceDataSystem_QueryRendererGroupInstancesMultiJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+QuerySortedMeshInstancesJob")]
            pub QuerySortedMeshInstancesJob = crate::UnityEngine::Rendering::InstanceDataSystem_QuerySortedMeshInstancesJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+ReallocateInstancesJob")]
            pub ReallocateInstancesJob = crate::UnityEngine::Rendering::InstanceDataSystem_ReallocateInstancesJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+ScatterTetrahedronCacheIndicesJob")]
            pub ScatterTetrahedronCacheIndicesJob = crate::UnityEngine::Rendering::InstanceDataSystem_ScatterTetrahedronCacheIndicesJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+TransformUpdateJob")]
            pub TransformUpdateJob = crate::UnityEngine::Rendering::InstanceDataSystem_TransformUpdateJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+UpdateCompactedInstanceVisibilityJob")]
            pub UpdateCompactedInstanceVisibilityJob = crate::UnityEngine::Rendering::InstanceDataSystem_UpdateCompactedInstanceVisibilityJob;
            #[cfg(feature = "UnityEngine+Rendering+InstanceDataSystem+UpdateRendererInstancesJob")]
            pub UpdateRendererInstancesJob = crate::UnityEngine::Rendering::InstanceDataSystem_UpdateRendererInstancesJob;
        }
        methods {
            static fn AtomicAddLengthNoResize<T>(list: __il::ByRef<crate::Unity::Collections::NativeList_1<T>>, count: i32) -> i32;
            inst fn DispatchMotionUpdateCommand(motionQueueCount: i32, transformInstanceQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, renderersParameters: crate::UnityEngine::Rendering::RenderersParameters, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn DispatchProbeUpdateCommand(queueCount: i32, probeInstanceQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, probeUpdateDataQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::SphericalHarmonicsL2>, probeOcclusionUpdateDataQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector4>, renderersParameters: crate::UnityEngine::Rendering::RenderersParameters, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn DispatchTransformUpdateCommand(initialize: bool, transformQueueCount: i32, transformInstanceQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, updateDataQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::TransformUpdatePacket>, boundingSphereUpdateDataQueue: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4>, renderersParameters: crate::UnityEngine::Rendering::RenderersParameters, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn DispatchWindDataCopyHistoryCommand(gpuInstanceIndices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>, renderersParameters: crate::UnityEngine::Rendering::RenderersParameters, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn Dispose();
            inst fn EnsureIndexQueueBufferCapacity(capacity: i32);
            inst fn EnsureProbeBuffersCapacity(capacity: i32);
            inst fn EnsureTransformBuffersCapacity(capacity: i32);
            inst fn FreeInstances(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>);
            inst fn FreeRendererGroupInstances(rendererGroupsID: crate::Unity::Collections::NativeArray_1<i32>);
            inst fn GetAliveInstancesOfType(instanceType: crate::UnityEngine::Rendering::InstanceType) -> i32;
            inst fn GetMaxInstancesOfType(instanceType: crate::UnityEngine::Rendering::InstanceType) -> i32;
            inst fn GetVisibleTreeInstances(compactedVisibilityMasks: __il::ByRef<crate::UnityEngine::Rendering::ParallelBitArray>, processedBits: __il::ByRef<crate::UnityEngine::Rendering::ParallelBitArray>, visibeTreeRendererIDs: crate::Unity::Collections::NativeList_1<i32>, visibeTreeInstances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>, becomeVisibleOnly: bool, becomeVisibeTreeInstancesCount: __il::ByRefMut<i32>);
            inst fn InitializeInstanceTransforms(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, localToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>, prevLocalToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>, renderersParameters: __il::ByRef<crate::UnityEngine::Rendering::RenderersParameters>, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn InternalSanityCheckStates() -> bool;
            ctor fn New(maxInstances: i32, enableBoundingSpheres: bool, resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>);
            inst fn ReallocateAndGetInstances(rendererData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupData>, instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>);
            inst fn ScheduleCollectInstancesLODGroupAndMasksJob(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, lodGroupAndMasks: crate::Unity::Collections::NativeArray_1<u32>) -> crate::Unity::Jobs::JobHandle;
            inst fn ScheduleInterpolateProbesAndUpdateTetrahedronCache(queueCount: i32, probeUpdateInstanceQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, compactTetrahedronCache: crate::Unity::Collections::NativeArray_1<i32>, probeQueryPosition: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>, probeUpdateDataQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::SphericalHarmonicsL2>, probeOcclusionUpdateDataQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector4>) -> crate::Unity::Jobs::JobHandle;
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeArray_1_0(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeArray_1_NativeArray_1_NativeList_1_2(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>, instancesOffset: crate::Unity::Collections::NativeArray_1<i32>, instancesCount: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeList_1_1(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleQuerySortedMeshInstancesJob(sortedMeshIDs: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle;
            inst fn ScheduleUpdateInstanceDataJob(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, rendererData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupData>, lodGroupDataMap: crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>) -> crate::Unity::Jobs::JobHandle;
            inst fn UpdateAllInstanceProbes(renderersParameters: __il::ByRef<crate::UnityEngine::Rendering::RenderersParameters>, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn UpdateInstanceMotions(renderersParameters: __il::ByRef<crate::UnityEngine::Rendering::RenderersParameters>, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn UpdateInstanceMotionsData(renderersParameters: __il::ByRef<crate::UnityEngine::Rendering::RenderersParameters>, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn UpdateInstanceProbesData(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, renderersParameters: __il::ByRef<crate::UnityEngine::Rendering::RenderersParameters>, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn UpdateInstanceTransforms(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, localToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>, renderersParameters: __il::ByRef<crate::UnityEngine::Rendering::RenderersParameters>, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn UpdateInstanceTransformsData(initialize: bool, instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, localToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>, prevLocalToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>, renderersParameters: __il::ByRef<crate::UnityEngine::Rendering::RenderersParameters>, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn UpdateInstanceWindDataHistory(gpuInstanceIndices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>, renderersParameters: crate::UnityEngine::Rendering::RenderersParameters, outputBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>);
            inst fn UpdatePerFrameInstanceVisibility(compactedVisibilityMasks: __il::ByRef<crate::UnityEngine::Rendering::ParallelBitArray>);
            inst fn _ctor(maxInstances: i32, enableBoundingSpheres: bool, resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>) = ".ctor";
            inst fn get_aliveInstances() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>;
            inst fn get_hasBoundingSpheres() -> bool;
            inst fn get_instanceData() -> crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly;
            inst fn get_sharedInstanceData() -> crate::UnityEngine::Rendering::CPUSharedInstanceData_ReadOnly;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+CalculateInterpolatedLightAndOcclusionProbesBatchJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/CalculateInterpolatedLightAndOcclusionProbesBatchJob", feature = "UnityEngine+Rendering+InstanceDataSystem+CalculateInterpolatedLightAndOcclusionProbesBatchJob")]
    struct InstanceDataSystem_CalculateInterpolatedLightAndOcclusionProbesBatchJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub probesCount: i32,
            pub lightProbesQuery: crate::UnityEngine::LightProbesQuery,
            pub queryPostitions: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
            pub compactTetrahedronCache: crate::Unity::Collections::NativeArray_1<i32>,
            pub probesSphericalHarmonics: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::SphericalHarmonicsL2>,
            pub probesOcclusion: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector4>,
        }
        consts {
            k_BatchSize: i32 = 1i32;
            k_CalculatedProbesPerBatch: i32 = 8i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+CollectInstancesLODGroupsAndMasksJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/CollectInstancesLODGroupsAndMasksJob", feature = "UnityEngine+Rendering+InstanceDataSystem+CollectInstancesLODGroupsAndMasksJob")]
    struct InstanceDataSystem_CollectInstancesLODGroupsAndMasksJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData_ReadOnly,
            pub lodGroupAndMasks: crate::Unity::Collections::NativeArray_1<u32>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+ComputeInstancesOffsetAndResizeInstancesArrayJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/ComputeInstancesOffsetAndResizeInstancesArrayJob", feature = "UnityEngine+Rendering+InstanceDataSystem+ComputeInstancesOffsetAndResizeInstancesArrayJob")]
    struct InstanceDataSystem_ComputeInstancesOffsetAndResizeInstancesArrayJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub instancesCount: crate::Unity::Collections::NativeArray_1<i32>,
            pub instancesOffset: crate::Unity::Collections::NativeArray_1<i32>,
            pub instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+FreeInstancesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/FreeInstancesJob", feature = "UnityEngine+Rendering+InstanceDataSystem+FreeInstancesJob")]
    struct InstanceDataSystem_FreeInstancesJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub instanceAllocators: crate::UnityEngine::Rendering::InstanceAllocators,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
            pub rendererGroupInstanceMultiHash: crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+FreeRendererGroupInstancesJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/FreeRendererGroupInstancesJob", feature = "UnityEngine+Rendering+InstanceDataSystem+FreeRendererGroupInstancesJob")]
    struct InstanceDataSystem_FreeRendererGroupInstancesJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub rendererGroupsID: crate::Unity::Collections::NativeArray_1<i32>,
            pub instanceAllocators: crate::UnityEngine::Rendering::InstanceAllocators,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
            pub rendererGroupInstanceMultiHash: crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+GetVisibleNonProcessedTreeInstancesJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/GetVisibleNonProcessedTreeInstancesJob", feature = "UnityEngine+Rendering+InstanceDataSystem+GetVisibleNonProcessedTreeInstancesJob")]
    struct InstanceDataSystem_GetVisibleNonProcessedTreeInstancesJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
            pub compactedVisibilityMasks: crate::UnityEngine::Rendering::ParallelBitArray,
            pub becomeVisible: bool,
            pub processedBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub rendererIDs: crate::Unity::Collections::NativeArray_1<i32>,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub atomicTreeInstancesCount: crate::Unity::Collections::LowLevel::Unsafe::UnsafeAtomicCounter32,
        }
        consts {
            k_BatchSize: i32 = 64i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+InstanceTransformUpdateIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/InstanceTransformUpdateIDs", feature = "UnityEngine+Rendering+InstanceDataSystem+InstanceTransformUpdateIDs")]
    class InstanceDataSystem_InstanceTransformUpdateIDs: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+InstanceWindDataUpdateIDs")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/InstanceWindDataUpdateIDs", feature = "UnityEngine+Rendering+InstanceDataSystem+InstanceWindDataUpdateIDs")]
    class InstanceDataSystem_InstanceWindDataUpdateIDs: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+MotionUpdateJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/MotionUpdateJob", feature = "UnityEngine+Rendering+InstanceDataSystem+MotionUpdateJob")]
    struct InstanceDataSystem_MotionUpdateJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub queueWriteBase: i32,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub atomicUpdateQueueCount: crate::Unity::Collections::LowLevel::Unsafe::UnsafeAtomicCounter32,
            pub transformUpdateInstanceQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
        }
        consts {
            k_BatchSize: i32 = 16i32;
        }
        methods {
            inst fn Execute(chunk_index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+ProbesUpdateJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/ProbesUpdateJob", feature = "UnityEngine+Rendering+InstanceDataSystem+ProbesUpdateJob")]
    struct InstanceDataSystem_ProbesUpdateJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
            pub atomicProbesQueueCount: crate::Unity::Collections::LowLevel::Unsafe::UnsafeAtomicCounter32,
            pub probeInstanceQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub compactTetrahedronCache: crate::Unity::Collections::NativeArray_1<i32>,
            pub probeQueryPosition: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Vector3>,
        }
        consts {
            k_BatchSize: i32 = 64i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+QueryRendererGroupInstancesCountJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/QueryRendererGroupInstancesCountJob", feature = "UnityEngine+Rendering+InstanceDataSystem+QueryRendererGroupInstancesCountJob")]
    struct InstanceDataSystem_QueryRendererGroupInstancesCountJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
            pub rendererGroupInstanceMultiHash: crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>,
            pub rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>,
            pub instancesCount: crate::Unity::Collections::NativeArray_1<i32>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+QueryRendererGroupInstancesJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/QueryRendererGroupInstancesJob", feature = "UnityEngine+Rendering+InstanceDataSystem+QueryRendererGroupInstancesJob")]
    struct InstanceDataSystem_QueryRendererGroupInstancesJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub rendererGroupInstanceMultiHash: crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>,
            pub rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub atomicNonFoundInstancesCount: crate::Unity::Collections::LowLevel::Unsafe::UnsafeAtomicCounter32,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+QueryRendererGroupInstancesMultiJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/QueryRendererGroupInstancesMultiJob", feature = "UnityEngine+Rendering+InstanceDataSystem+QueryRendererGroupInstancesMultiJob")]
    struct InstanceDataSystem_QueryRendererGroupInstancesMultiJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub rendererGroupInstanceMultiHash: crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>,
            pub rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>,
            pub instancesOffsets: crate::Unity::Collections::NativeArray_1<i32>,
            pub instancesCounts: crate::Unity::Collections::NativeArray_1<i32>,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub atomicNonFoundSharedInstancesCount: crate::Unity::Collections::LowLevel::Unsafe::UnsafeAtomicCounter32,
            pub atomicNonFoundInstancesCount: crate::Unity::Collections::LowLevel::Unsafe::UnsafeAtomicCounter32,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+QuerySortedMeshInstancesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/QuerySortedMeshInstancesJob", feature = "UnityEngine+Rendering+InstanceDataSystem+QuerySortedMeshInstancesJob")]
    struct InstanceDataSystem_QuerySortedMeshInstancesJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
            pub sortedMeshID: crate::Unity::Collections::NativeArray_1<i32>,
            pub instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>,
        }
        consts {
            k_BatchSize: i32 = 64i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+ReallocateInstancesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/ReallocateInstancesJob", feature = "UnityEngine+Rendering+InstanceDataSystem+ReallocateInstancesJob")]
    struct InstanceDataSystem_ReallocateInstancesJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub implicitInstanceIndices: bool,
            pub rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>,
            pub packedRendererData: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedRendererData>,
            pub instanceOffsets: crate::Unity::Collections::NativeArray_1<i32>,
            pub instanceCounts: crate::Unity::Collections::NativeArray_1<i32>,
            pub instanceAllocators: crate::UnityEngine::Rendering::InstanceAllocators,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub rendererGroupInstanceMultiHash: crate::Unity::Collections::NativeParallelMultiHashMap_2<i32, crate::UnityEngine::Rendering::InstanceHandle>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+ScatterTetrahedronCacheIndicesJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/ScatterTetrahedronCacheIndicesJob", feature = "UnityEngine+Rendering+InstanceDataSystem+ScatterTetrahedronCacheIndicesJob")]
    struct InstanceDataSystem_ScatterTetrahedronCacheIndicesJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub probeInstances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub compactTetrahedronCache: crate::Unity::Collections::NativeArray_1<i32>,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+TransformUpdateJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/TransformUpdateJob", feature = "UnityEngine+Rendering+InstanceDataSystem+TransformUpdateJob")]
    struct InstanceDataSystem_TransformUpdateJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub initialize: bool,
            pub enableBoundingSpheres: bool,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub localToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>,
            pub prevLocalToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>,
            pub atomicTransformQueueCount: crate::Unity::Collections::LowLevel::Unsafe::UnsafeAtomicCounter32,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub transformUpdateInstanceQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub transformUpdateDataQueue: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::TransformUpdatePacket>,
            pub boundingSpheresDataQueue: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4>,
        }
        consts {
            k_BatchSize: i32 = 64i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+UpdateCompactedInstanceVisibilityJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/UpdateCompactedInstanceVisibilityJob", feature = "UnityEngine+Rendering+InstanceDataSystem+UpdateCompactedInstanceVisibilityJob")]
    struct InstanceDataSystem_UpdateCompactedInstanceVisibilityJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub compactedVisibilityMasks: crate::UnityEngine::Rendering::ParallelBitArray,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
        }
        consts {
            k_BatchSize: i32 = 64i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceDataSystem+UpdateRendererInstancesJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceDataSystem/UpdateRendererInstancesJob", feature = "UnityEngine+Rendering+InstanceDataSystem+UpdateRendererInstancesJob")]
    struct InstanceDataSystem_UpdateRendererInstancesJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub implicitInstanceIndices: bool,
            pub rendererData: crate::UnityEngine::Rendering::GPUDrivenRendererGroupData,
            pub instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>,
            pub lodGroupDataMap: crate::Unity::Collections::NativeParallelHashMap_2<i32, crate::UnityEngine::Rendering::GPUInstanceIndex>,
            pub instanceData: crate::UnityEngine::Rendering::CPUInstanceData,
            pub sharedInstanceData: crate::UnityEngine::Rendering::CPUSharedInstanceData,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
