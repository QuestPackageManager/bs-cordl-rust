use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceCullingBatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceCullingBatcher", feature = "UnityEngine+Rendering+InstanceCullingBatcher")]
    class InstanceCullingBatcher: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_BatchersContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>,
            pub m_DrawInstanceData: __il::Gc<crate::UnityEngine::Rendering::CPUDrawInstanceData>,
            pub m_BRG: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup>,
            pub m_GlobalBatchIDs: crate::Unity::Collections::NativeParallelHashMap_2<u32, crate::UnityEngine::Rendering::BatchID>,
            pub m_Culler: crate::UnityEngine::Rendering::InstanceCuller,
            pub m_BatchMaterialHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMaterialID>,
            pub m_PackedMaterialHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
            pub m_BatchMeshHash: crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMeshID>,
            pub m_CachedInstanceDataBufferLayoutVersion: i32,
            pub m_OnCompleteCallback: __il::Gc<crate::UnityEngine::Rendering::OnCullingCompleteCallback>,
        }
        methods {
            inst fn BuildBatch(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, rendererData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupData>, registerMaterialsAndMeshes: bool);
            inst fn DestroyDrawInstances(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>);
            inst fn DestroyMaterials(destroyedMaterials: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn DestroyMeshes(destroyedMeshes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn Dispose();
            inst fn GetBatchID(componentsOverriden: crate::UnityEngine::Rendering::InstanceComponentGroup) -> crate::UnityEngine::Rendering::BatchID;
            inst fn GetCompactedVisibilityMasks(syncCullingJobs: bool) -> crate::UnityEngine::Rendering::ParallelBitArray;
            inst fn GetDrawInstanceData() -> __il::Gc<crate::UnityEngine::Rendering::CPUDrawInstanceData>;
            inst fn InstanceOccludersUpdated(viewInstanceID: i32, subviewMask: i32);
            ctor fn New(batcherContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>, desc: crate::UnityEngine::Rendering::InstanceCullingBatcherDesc, onFinishedCulling: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup_OnFinishedCulling>);
            inst fn OnBeginCameraRendering(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnEndCameraRendering(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnEndContextRendering();
            inst fn OnFinishedCulling(customCullingResult: crate::System::IntPtr);
            inst fn OnPerformCulling(rendererGroup: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup>, cc: crate::UnityEngine::Rendering::BatchCullingContext, cullingOutput: crate::UnityEngine::Rendering::BatchCullingOutput, userContext: crate::System::IntPtr) -> crate::Unity::Jobs::JobHandle;
            inst fn PostCullBeginCameraRendering(context: crate::UnityEngine::Rendering::RenderRequestBatcherContext);
            inst fn RegisterBatchMaterials(usedMaterialIDs: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>>, usedPackedMaterialDatas: __il::ByRef<crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>);
            inst fn RegisterBatchMeshes(meshIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn SchedulePackedMaterialCacheUpdate(materialIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, packedMaterialDatas: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>) -> crate::Unity::Jobs::JobHandle;
            inst fn UpdateFrame();
            inst fn UpdateInstanceDataBufferLayoutVersion();
            inst fn _ctor(batcherContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>, desc: crate::UnityEngine::Rendering::InstanceCullingBatcherDesc, onFinishedCulling: __il::Gc<crate::UnityEngine::Rendering::BatchRendererGroup_OnFinishedCulling>) = ".ctor";
            inst fn get_batchMaterialHash() -> crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::BatchMaterialID>;
            inst fn get_culler() -> crate::UnityEngine::Rendering::InstanceCuller as __il::ByRefMut<crate::UnityEngine::Rendering::InstanceCuller>;
            inst fn get_packedMaterialHash() -> crate::Unity::Collections::NativeParallelHashMap_2<crate::UnityEngine::EntityId, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>;
        }
    }
}
