use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderersBatchersContext")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderersBatchersContext", feature = "UnityEngine+Rendering+RenderersBatchersContext")]
    class RenderersBatchersContext: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_InstanceDataSystem: __il::Gc<crate::UnityEngine::Rendering::InstanceDataSystem>,
            pub m_Resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>,
            pub m_GPUDrivenProcessor: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenProcessor>,
            pub m_LODGroupDataPool: __il::Gc<crate::UnityEngine::Rendering::LODGroupDataPool>,
            pub m_InstanceDataBuffer: __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>,
            pub m_RenderersParameters: crate::UnityEngine::Rendering::RenderersParameters,
            pub m_UploadResources: crate::UnityEngine::Rendering::GPUInstanceDataBufferUploader_GPUResources,
            pub m_GrowerResources: crate::UnityEngine::Rendering::GPUInstanceDataBufferGrower_GPUResources,
            pub m_CmdBuffer: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>,
            pub m_CachedAmbientProbe: crate::UnityEngine::Rendering::SphericalHarmonicsL2,
            pub m_SmallMeshScreenPercentage: f32,
            pub m_UpdateLODGroupCallback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataCallback>,
            pub m_TransformLODGroupCallback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenLODGroupDataCallback>,
            pub m_OcclusionCullingCommon: __il::Gc<crate::UnityEngine::Rendering::OcclusionCullingCommon>,
            pub m_DebugStats: __il::Gc<crate::UnityEngine::Rendering::DebugRendererBatcherStats>,
        }
        methods {
            inst fn ChangeInstanceBufferVersion();
            inst fn CreateDataBufferUploader(capacity: i32, instanceType: crate::UnityEngine::Rendering::InstanceType) -> crate::UnityEngine::Rendering::GPUInstanceDataBufferUploader;
            inst fn DestroyLODGroups(destroyed: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn Dispose();
            inst fn EnsureInstanceBufferCapacity();
            inst fn FreeInstances(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>);
            inst fn FreePerCameraInstanceData(cameraIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn FreeRendererGroupInstances(rendererGroupsID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn GetAliveInstancesOfType(instanceType: crate::UnityEngine::Rendering::InstanceType) -> i32;
            inst fn GetInstanceDataBuffer() -> __il::Gc<crate::UnityEngine::Rendering::GPUInstanceDataBuffer>;
            inst fn GetMaxInstancesOfType(instanceType: crate::UnityEngine::Rendering::InstanceType) -> i32;
            inst fn GetRendererInstanceHandle(rendererID: crate::UnityEngine::EntityId) -> crate::UnityEngine::Rendering::InstanceHandle;
            inst fn GetVisibleTreeInstances(compactedVisibilityMasks: __il::ByRef<crate::UnityEngine::Rendering::ParallelBitArray>, processedBits: __il::ByRef<crate::UnityEngine::Rendering::ParallelBitArray>, visibeTreeRendererIDs: crate::Unity::Collections::NativeList_1<i32>, visibeTreeInstances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>, becomeVisibleOnly: bool, becomeVisibeTreeInstancesCount: __il::ByRefMut<i32>);
            inst fn GrowInstanceBuffer(instanceNumInfo: __il::ByRef<crate::UnityEngine::Rendering::InstanceNumInfo>);
            inst fn InitializeInstanceTransforms(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, localToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>, prevLocalToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>);
            ctor fn New(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderersBatchersContextDesc>, gpuDrivenProcessor: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenProcessor>, resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>);
            inst fn ReallocateAndGetInstances(rendererData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupData>, instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>);
            inst fn ScheduleCollectInstancesLODGroupAndMasksJob(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, lodGroupAndMasks: crate::Unity::Collections::NativeArray_1<u32>) -> crate::Unity::Jobs::JobHandle;
            inst fn ScheduleQueryMeshInstancesJob(sortedMeshIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle;
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeArray_1_0(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeArray_1_NativeArray_1_NativeList_1_2(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, instancesOffset: crate::Unity::Collections::NativeArray_1<i32>, instancesCount: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeList_1_1(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleUpdateInstanceDataJob(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, rendererData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupData>) -> crate::Unity::Jobs::JobHandle;
            inst fn SubmitToGpu_NativeArray_1_ByRefMut__cordl_bool0(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, uploader: __il::ByRefMut<crate::UnityEngine::Rendering::GPUInstanceDataBufferUploader>, submitOnlyWrittenParams: bool) = "SubmitToGpu";
            inst fn SubmitToGpu_NativeArray_1_ByRefMut__cordl_bool1(gpuInstanceIndices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>, uploader: __il::ByRefMut<crate::UnityEngine::Rendering::GPUInstanceDataBufferUploader>, submitOnlyWrittenParams: bool) = "SubmitToGpu";
            inst fn TransformLODGroupData(lodGroupData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenLODGroupData>);
            inst fn TransformLODGroups(lodGroupsID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn UpdateAmbientProbeAndGpuBuffer(forceUpdate: bool);
            inst fn UpdateCameras(cameraIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn UpdateFrame();
            inst fn UpdateInstanceMotions();
            inst fn UpdateInstanceTransforms(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, localToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>);
            inst fn UpdateInstanceWindDataHistory(gpuInstanceIndices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUInstanceIndex>);
            inst fn UpdateLODGroupData(lodGroupData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenLODGroupData>);
            inst fn UpdateLODGroups(changedID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn UpdatePerFrameInstanceVisibility(compactedVisibilityMasks: __il::ByRef<crate::UnityEngine::Rendering::ParallelBitArray>);
            inst fn _ctor(desc: __il::ByRef<crate::UnityEngine::Rendering::RenderersBatchersContextDesc>, gpuDrivenProcessor: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenProcessor>, resources: __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>) = ".ctor";
            inst fn get_activeLodGroupCount() -> i32;
            inst fn get_aliveInstances() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>;
            inst fn get_cachedAmbientProbe() -> crate::UnityEngine::Rendering::SphericalHarmonicsL2;
            inst fn get_cameraCount() -> i32;
            inst fn get_debugStats() -> __il::Gc<crate::UnityEngine::Rendering::DebugRendererBatcherStats>;
            inst fn get_defaultDescriptions() -> crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::GPUInstanceComponentDesc>;
            inst fn get_defaultMetadata() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::MetadataValue>;
            inst fn get_gpuInstanceDataBuffer() -> __il::Gc<crate::UnityEngine::GraphicsBuffer>;
            inst fn get_hasBoundingSpheres() -> bool;
            inst fn get_instanceData() -> crate::UnityEngine::Rendering::CPUInstanceData_ReadOnly;
            inst fn get_instanceDataBuffer() -> crate::UnityEngine::Rendering::GPUInstanceDataBuffer_ReadOnly;
            inst fn get_instanceDataBufferLayoutVersion() -> i32;
            inst fn get_instanceDataBufferVersion() -> i32;
            inst fn get_lodGroupCullingData() -> crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::LODGroupCullingData>;
            inst fn get_occlusionCullingCommon() -> __il::Gc<crate::UnityEngine::Rendering::OcclusionCullingCommon>;
            inst fn get_perCameraInstanceData() -> crate::UnityEngine::Rendering::CPUPerCameraInstanceData;
            inst fn get_renderersParameters() -> crate::UnityEngine::Rendering::RenderersParameters;
            inst fn get_resources() -> __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawerResources>;
            inst fn get_sharedInstanceData() -> crate::UnityEngine::Rendering::CPUSharedInstanceData_ReadOnly;
            inst fn get_smallMeshScreenPercentage() -> f32;
        }
    }
}
