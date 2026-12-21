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
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawer+ClassifyMaterialsJob")]
            pub ClassifyMaterialsJob = crate::UnityEngine::Rendering::GPUResidentDrawer_ClassifyMaterialsJob;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawer+FindRenderersFromMaterialJob")]
            pub FindRenderersFromMaterialJob = crate::UnityEngine::Rendering::GPUResidentDrawer_FindRenderersFromMaterialJob;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawer+FindUnsupportedRenderersJob")]
            pub FindUnsupportedRenderersJob = crate::UnityEngine::Rendering::GPUResidentDrawer_FindUnsupportedRenderersJob;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawer+GetMaterialsWithChangedPackedMaterialJob")]
            pub GetMaterialsWithChangedPackedMaterialJob = crate::UnityEngine::Rendering::GPUResidentDrawer_GetMaterialsWithChangedPackedMaterialJob;
            #[cfg(feature = "UnityEngine+Rendering+GPUResidentDrawer+Strings")]
            pub Strings = crate::UnityEngine::Rendering::GPUResidentDrawer_Strings;
        }
        methods {
            inst fn AppendNewInstance(rendererGroupID: i32, instanceTransform: __il::ByRef<crate::UnityEngine::Matrix4x4>) -> crate::UnityEngine::Rendering::InstanceHandle;
            inst fn ClassifyMaterials(materials: crate::Unity::Collections::NativeArray_1<i32>, unsupportedMaterials: __il::ByRefMut<crate::Unity::Collections::NativeList_1<i32>>, supportedMaterials: __il::ByRefMut<crate::Unity::Collections::NativeList_1<i32>>, supportedPackedMaterialDatas: __il::ByRefMut<crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>>, allocator: crate::Unity::Collections::Allocator);
            static fn CleanUp();
            inst fn Dispose();
            inst fn FindRenderersFromMaterials(sortedExcludeRenderers: crate::Unity::Collections::NativeArray_1<i32>, materials: crate::Unity::Collections::NativeHashSet_1<i32>, rendererListAllocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeList_1<i32>;
            inst fn FindUnsupportedRenderers(unsupportedMaterials: crate::Unity::Collections::NativeArray_1<i32>) -> crate::Unity::Collections::NativeList_1<i32>;
            inst fn FreeInstances(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>);
            inst fn FreeRendererGroupInstances(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>, unsupportedRendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>);
            static fn GetDebugStats() -> __il::Gc<crate::UnityEngine::Rendering::DebugRendererBatcherStats>;
            static fn GetGlobalSettingsFromRPAsset() -> crate::UnityEngine::Rendering::GPUResidentDrawerSettings;
            inst fn GetMaterialsWithChangedPackedMaterial(materials: crate::Unity::Collections::NativeArray_1<i32>, packedMaterialDatas: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>, allocator: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::NativeHashSet_1<i32>;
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
            inst fn ProcessLODGroups(changedID: crate::Unity::Collections::NativeArray_1<i32>, destroyed: crate::Unity::Collections::NativeArray_1<i32>, transformedID: crate::Unity::Collections::NativeArray_1<i32>);
            inst fn ProcessMaterials(destroyedID: crate::Unity::Collections::NativeArray_1<i32>, unsupportedMaterials: crate::Unity::Collections::NativeArray_1<i32>);
            inst fn ProcessMeshes(destroyedID: crate::Unity::Collections::NativeArray_1<i32>);
            inst fn ProcessRendererMaterialChanges(excludedRenderers: crate::Unity::Collections::NativeArray_1<i32>, changedMaterials: crate::Unity::Collections::NativeArray_1<i32>, changedPackedMaterialDatas: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>);
            inst fn ProcessRenderers(rendererChanges: crate::UnityEngine::TypeDispatchData, unsupportedRenderers: crate::Unity::Collections::NativeArray_1<i32>);
            static fn Recreate(settings: crate::UnityEngine::Rendering::GPUResidentDrawerSettings);
            static fn Reinitialize();
            static fn ReinitializeIfNeeded();
            inst fn RemoveFromPlayerLoop();
            static fn RenderDebugOccluderOverlay(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, debugSettings: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>, screenPos: crate::UnityEngine::Vector2, maxHeight: f32, colorBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            static fn RenderDebugOcclusionTestOverlay(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, debugSettings: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>, viewInstanceID: i32, colorBuffer: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn ScheduleQueryMeshInstancesJob(sortedMeshIDs: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle;
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeArray_1_0(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeArray_1_NativeArray_1_NativeList_1_2(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>, instancesOffset: crate::Unity::Collections::NativeArray_1<i32>, instancesCount: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn ScheduleQueryRendererGroupInstancesJob_NativeList_1_1(rendererGroupIDs: crate::Unity::Collections::NativeArray_1<i32>, instances: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::InstanceHandle>) -> crate::Unity::Jobs::JobHandle = "ScheduleQueryRendererGroupInstancesJob";
            inst fn TransformInstances(instances: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::InstanceHandle>, localToWorldMatrices: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Matrix4x4>);
            static fn UpdateInstanceOccluders(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, occluderParameters: __il::ByRef<crate::UnityEngine::Rendering::OccluderParameters>, occluderSubviewUpdates: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::OccluderSubviewUpdate>);
            inst fn _ctor(settings: crate::UnityEngine::Rendering::GPUResidentDrawerSettings, maxInstanceCount: i32, maxTreeInstanceCount: i32) = ".ctor";
            inst fn get_batcher() -> __il::Gc<crate::UnityEngine::Rendering::GPUResidentBatcher>;
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::GPUResidentDrawer>;
            inst fn get_settings() -> crate::UnityEngine::Rendering::GPUResidentDrawerSettings;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawer+ClassifyMaterialsJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawer/ClassifyMaterialsJob", feature = "UnityEngine+Rendering+GPUResidentDrawer+ClassifyMaterialsJob")]
    struct GPUResidentDrawer_ClassifyMaterialsJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub batchMaterialHash: crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<i32, crate::UnityEngine::Rendering::BatchMaterialID>,
            pub materialIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub supportedMaterialIDs: crate::Unity::Collections::NativeList_1<i32>,
            pub unsupportedMaterialIDs: crate::Unity::Collections::NativeList_1<i32>,
            pub supportedPackedMaterialDatas: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawer+FindRenderersFromMaterialJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawer/FindRenderersFromMaterialJob", feature = "UnityEngine+Rendering+GPUResidentDrawer+FindRenderersFromMaterialJob")]
    struct GPUResidentDrawer_FindRenderersFromMaterialJob {
        implements {
            crate::Unity::Jobs::IJobParallelForBatch,
        }
        fields {
            pub materialIDs: crate::Unity::Collections::NativeHashSet_1_ReadOnly<i32>,
            pub materialIDArrays: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SmallIntegerArray>,
            pub rendererGroupIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub sortedExcludeRendererIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub selectedRenderGroups: crate::Unity::Collections::NativeList_1_ParallelWriter<i32>,
        }
        consts {
            k_BatchSize: i32 = 128i32;
        }
        methods {
            inst fn Execute(startIndex: i32, count: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawer+FindUnsupportedRenderersJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawer/FindUnsupportedRenderersJob", feature = "UnityEngine+Rendering+GPUResidentDrawer+FindUnsupportedRenderersJob")]
    struct GPUResidentDrawer_FindUnsupportedRenderersJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub unsupportedMaterials: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub materialIDArrays: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::SmallIntegerArray>,
            pub rendererGroups: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub unsupportedRenderers: crate::Unity::Collections::NativeList_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawer+GetMaterialsWithChangedPackedMaterialJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawer/GetMaterialsWithChangedPackedMaterialJob", feature = "UnityEngine+Rendering+GPUResidentDrawer+GetMaterialsWithChangedPackedMaterialJob")]
    struct GPUResidentDrawer_GetMaterialsWithChangedPackedMaterialJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub materialIDs: crate::Unity::Collections::NativeArray_1_ReadOnly<i32>,
            pub packedMaterialDatas: crate::Unity::Collections::NativeArray_1_ReadOnly<crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
            pub packedMaterialHash: crate::Unity::Collections::NativeParallelHashMap_2_ReadOnly<i32, crate::UnityEngine::Rendering::GPUDrivenPackedMaterialData>,
            pub filteredMaterials: crate::Unity::Collections::NativeHashSet_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+GPUResidentDrawer+Strings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "GPUResidentDrawer/Strings", feature = "UnityEngine+Rendering+GPUResidentDrawer+Strings")]
    class GPUResidentDrawer_Strings: __il::Il2CppObject {}
}
