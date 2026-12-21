use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentBatcher")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentBatcher", feature = "UnityEngine+Rendering+GPUResidentBatcher")]
    class GPUResidentBatcher: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_ProcessedThisFrameTreeBits: crate::UnityEngine::Rendering::ParallelBitArray,
            pub m_BatchersContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>,
            pub m_GPUDrivenProcessor: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenProcessor>,
            pub m_UpdateRendererInstancesAndBatchesCallback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataCallback>,
            pub m_UpdateRendererBatchesCallback: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenRendererDataCallback>,
            pub m_InstanceCullingBatcher: __il::Gc<crate::UnityEngine::Rendering::InstanceCullingBatcher>,
        }
        methods {
            inst fn DestroyDrawInstances(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>);
            inst fn DestroyMaterials(destroyedMaterials: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn DestroyMeshes(destroyedMeshes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn Dispose();
            inst fn FreeRendererGroupInstances(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn InstanceOcclusionTest(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, settings: __il::ByRef<crate::UnityEngine::Rendering::OcclusionCullingSettings>, subviewOcclusionTests: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::SubviewOcclusionTest>);
            ctor fn New(batcherContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>, instanceCullerBatcherDesc: crate::UnityEngine::Rendering::InstanceCullingBatcherDesc, gpuDrivenProcessor: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenProcessor>);
            inst fn OnBeginCameraRendering(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnBeginContextRendering();
            inst fn OnEndCameraRendering(camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnEndContextRendering();
            inst fn OnFinishedCulling(customCullingResult: crate::System::IntPtr);
            inst fn OnSetupAmbientProbe();
            inst fn PostCullBeginCameraRendering(context: crate::UnityEngine::Rendering::RenderRequestBatcherContext);
            inst fn ProcessTrees();
            inst fn SchedulePackedMaterialCacheUpdate(materialIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, packedMaterialDatas: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>) -> crate::Unity::Jobs::JobHandle;
            inst fn UpdateFrame();
            inst fn UpdateInstanceOccluders(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, occluderParams: __il::ByRef<crate::UnityEngine::Rendering::OccluderParameters>, occluderSubviewUpdates: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::OccluderSubviewUpdate>);
            inst fn UpdateRendererBatches(rendererData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupData>, meshes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Mesh>>>, materials: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Material>>>);
            inst fn UpdateRendererInstancesAndBatches(rendererData: __il::ByRef<crate::UnityEngine::Rendering::GPUDrivenRendererGroupData>, meshes: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Mesh>>>, materials: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::Material>>>);
            inst fn UpdateRenderers(renderersID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, materialUpdateOnly: bool);
            inst fn UpdateSpeedTreeWindAndUploadWindParamsToGPU(treeRendererIDs: crate::Unity::Collections::NativeArray_1<i32>, treeInstances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, history: bool);
            inst fn _ctor(batcherContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>, instanceCullerBatcherDesc: crate::UnityEngine::Rendering::InstanceCullingBatcherDesc, gpuDrivenProcessor: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenProcessor>) = ".ctor";
            inst fn get_batchersContext() -> __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>;
            inst fn get_instanceCullingBatcher() -> __il::Gc<crate::UnityEngine::Rendering::InstanceCullingBatcher>;
            inst fn get_occlusionCullingCommon() -> __il::Gc<crate::UnityEngine::Rendering::OcclusionCullingCommon>;
        }
    }
}
