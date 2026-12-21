use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawer", feature = "UnityEngine+Rendering+GPUResidentDrawer")]
    class GPUResidentDrawer: __il::Il2CppObject {
        fields {
            pub m_ContextIntPtr: crate::System::IntPtr,
            pub m_Settings: crate::UnityEngine::Rendering::GPUResidentDrawerSettings,
            pub m_GPUDrivenProcessor: __il::Gc<crate::UnityEngine::Rendering::GPUDrivenProcessor>,
            pub m_BatchersContext: __il::Gc<crate::UnityEngine::Rendering::RenderersBatchersContext>,
            pub m_Batcher: __il::Gc<crate::UnityEngine::Rendering::GPUResidentBatcher>,
            pub m_Dispatcher: __il::Gc<crate::UnityEngine::ObjectDispatcher>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawer+FindRenderersFromMaterialOrMeshJob")]
            pub FindRenderersFromMaterialOrMeshJob = crate::UnityEngine::Rendering::GPUResidentDrawer_FindRenderersFromMaterialOrMeshJob;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawer+Strings")]
            pub Strings = crate::UnityEngine::Rendering::GPUResidentDrawer_Strings;
        }
        methods {
            inst fn AppendNewInstance(rendererGroupID: i32, instanceTransform: __il::ByRef<crate::UnityEngine::Matrix4x4>) -> crate::UnityEngine::Rendering::InstanceHandle;
            inst fn ClassifyMaterials(materials: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, unsupportedMaterials: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, supportedMaterials: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>, supportedPackedMaterialDatas: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, allocator: crate::Unity::Collections::Allocator);
            static fn CleanUp();
            inst fn Dispose();
            inst fn FindRenderersFromMaterialsOrMeshes(sortedExcludeRenderers: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, materials: crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>, meshes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, rendererListAllocator: crate::Unity::Collections::Allocator) -> crate::System::ValueTuple_2<crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>, crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>>;
            inst fn FindUnsupportedRenderers(unsupportedMaterials: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>) -> crate::Unity::Collections::NativeList_1<crate::UnityEngine::EntityId>;
            inst fn FreeInstances(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>);
            inst fn FreeRendererGroupInstances(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, unsupportedRendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            static fn GetDebugStats() -> __il::Gc<crate::UnityEngine::Rendering::DebugRendererBatcherStats>;
            static fn GetGlobalSettingsFromRPAsset() -> crate::UnityEngine::Rendering::GPUResidentDrawerSettings;
            inst fn GetMaterialsWithChangedPackedMaterial(materials: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, packedMaterialDatas: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>, allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeHashSet_1<crate::UnityEngine::EntityId>;
            inst fn InsertIntoPlayerLoop();
            static fn InstanceOcclusionTest(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, settings: __il::ByRef<crate::UnityEngine::Rendering::OcclusionCullingSettings>, subviewOcclusionTests: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::SubviewOcclusionTest>);
            static fn IsEnabled() -> bool;
            static fn IsForcedOnViaCommandLine() -> bool;
            static fn IsGPUResidentDrawerSupportedBySRP(settings: crate::UnityEngine::Rendering::GPUResidentDrawerSettings, message: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, severity: __il::ByRefMut<crate::UnityEngine::LogType>) -> bool;
            static fn IsInstanceOcclusionCullingEnabled() -> bool;
            static fn IsOcclusionForcedOnViaCommandLine() -> bool;
            static fn IsProjectSupported_0() -> bool = "IsProjectSupported";
            static fn IsProjectSupported_ByRefMut_ByRefMut1(message: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, severity: __il::ByRefMut<crate::UnityEngine::LogType>) -> bool = "IsProjectSupported";
            static fn LogMessage(message: __il::Gc<__il::Il2CppString>, severity: crate::UnityEngine::LogType);
            ctor fn New(settings: crate::UnityEngine::Rendering::GPUResidentDrawerSettings, maxInstanceCount: i32, maxTreeInstanceCount: i32);
            inst fn OnBeginCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnBeginContextRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            inst fn OnEndCameraRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, camera: __il::Gc<crate::UnityEngine::Camera>);
            inst fn OnEndContextRendering(context: crate::UnityEngine::Rendering::ScriptableRenderContext, cameras: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Camera>>>);
            inst fn OnSceneLoaded(scene: crate::UnityEngine::SceneManagement::Scene, mode: crate::UnityEngine::SceneManagement::LoadSceneMode);
            static fn OnSetupAmbientProbe();
            static fn PostCullBeginCameraRendering(context: crate::UnityEngine::Rendering::RenderRequestBatcherContext);
            inst fn PostPostLateUpdate();
            static fn PostPostLateUpdateStatic();
            inst fn ProcessCameras(changedIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, destroyedIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn ProcessLODGroups(changedID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, destroyed: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, transformedID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn ProcessMaterials(destroyedID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, unsupportedMaterials: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn ProcessMeshes(destroyedID: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn ProcessRendererMaterialAndMeshChanges(excludedRenderers: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, changedMaterials: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, changedPackedMaterialDatas: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>, changedMeshes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            inst fn ProcessRenderers(rendererChanges: crate::UnityEngine::TypeDispatchData, unsupportedRenderers: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>);
            static fn Recreate(settings: crate::UnityEngine::Rendering::GPUResidentDrawerSettings);
            static fn Reinitialize();
            static fn ReinitializeIfNeeded();
            inst fn RemoveFromPlayerLoop();
            static fn RenderDebugOccluderOverlay(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, debugSettings: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>, screenPos: crate::UnityEngine::Vector2, maxHeight: f32, colorBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            static fn RenderDebugOcclusionTestOverlay(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, debugSettings: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>, viewInstanceID: i32, colorBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn ScheduleQueryMeshInstancesJob(sortedMeshIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle;
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeArray_1_0(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeArray_1_NativeArray_1_NativeList_1_2(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, instancesOffset: crate::Unity::Collections::NativeArray_1<i32>, instancesCount: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeList_1_1(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::EntityId>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn TransformInstances(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, localToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>);
            static fn UpdateInstanceOccluders(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, occluderParameters: __il::ByRef<crate::UnityEngine::Rendering::OccluderParameters>, occluderSubviewUpdates: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::OccluderSubviewUpdate>);
            inst fn _ctor(settings: crate::UnityEngine::Rendering::GPUResidentDrawerSettings, maxInstanceCount: i32, maxTreeInstanceCount: i32) = ".ctor";
            static fn get_ForceOcclusion() -> bool;
            static fn get_MaintainContext() -> bool;
            inst fn get_batcher() -> __il::Gc<crate::UnityEngine::Rendering::GPUResidentBatcher>;
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawer>;
            inst fn get_settings() -> crate::UnityEngine::Rendering::GPUResidentDrawerSettings;
            static fn set_ForceOcclusion(value: bool);
            static fn set_MaintainContext(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawer+FindRenderersFromMaterialOrMeshJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawer/FindRenderersFromMaterialOrMeshJob", feature = "UnityEngine+Rendering+GPUResidentDrawer+FindRenderersFromMaterialOrMeshJob")]
    struct GPUResidentDrawer_FindRenderersFromMaterialOrMeshJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub materialIDs: crate::Unity::Collections::NativeHashSet_1_ReadOnly<crate::UnityEngine::EntityId>,
            pub materialIDArrays: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SmallEntityIdArray>,
            pub meshIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
            pub meshIDArray: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
            pub rendererGroupIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
            pub sortedExcludeRendererIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::EntityId>,
            pub selectedRenderGroupsForMaterials: crate::Unity::Collections::NativeList_1_ParallelWriter<crate::UnityEngine::EntityId>,
            pub selectedRenderGroupsForMeshes: crate::Unity::Collections::NativeList_1_ParallelWriter<crate::UnityEngine::EntityId>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawer+Strings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawer/Strings", feature = "UnityEngine+Rendering+GPUResidentDrawer+Strings")]
    class GPUResidentDrawer_Strings: __il::Il2CppObject {}
}
