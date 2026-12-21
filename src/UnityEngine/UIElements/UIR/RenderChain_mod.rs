use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderChain")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderChain", feature = "UnityEngine+UIElements+UIR+RenderChain")]
    class RenderChain: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_FirstCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub m_DirtyTracker: crate::UnityEngine::UIElements::UIR::RenderChain_DepthOrderedDirtyTracking,
            pub m_VisualChangesProcessor: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain_VisualChangesProcessor>,
            pub m_CommandPool: __il::Gc<crate::UnityEngine::UIElements::UIR::LinkedPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>>,
            pub m_ExtraDataPool: __il::Gc<crate::UnityEngine::UIElements::UIR::LinkedPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::ExtraRenderChainVEData>>>,
            pub m_MeshHandleNodePool: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNodePool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>>>,
            pub m_TexturePool: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNodePool_1<crate::UnityEngine::UIElements::UIR::TextureEntry>>,
            pub m_ExtraData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::VisualElement>, __il::Gc<crate::UnityEngine::UIElements::UIR::ExtraRenderChainVEData>>>,
            pub m_MeshGenerationDeferrer: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer>,
            pub m_DefaultMat: __il::Gc<crate::UnityEngine::Material>,
            pub m_BlockDirtyRegistration: bool,
            pub m_Stats: crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
            pub m_StatsElementsAdded: u32,
            pub m_StatsElementsRemoved: u32,
            pub m_TextureRegistry: __il::Gc<crate::UnityEngine::UIElements::TextureRegistry>,
            pub _opacityIdAccelerator_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::OpacityIdAccelerator>,
            pub _disposed_k__BackingField: bool,
            pub _panel_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>,
            pub _device_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>,
            pub _atlas_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>,
            pub _vectorImageManager_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageManager>,
            pub _tempMeshAllocator_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::TempMeshAllocatorImpl>,
            pub _meshWriteDataPool_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshWriteDataPool>,
            pub entryRecorder: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryRecorder>,
            pub _meshGenerationNodeManager_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::MeshGenerationNodeManager>,
            pub _jobManager_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::JobManager>,
            pub shaderInfoAllocator: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRVEShaderInfoAllocator>,
            pub _drawStats_k__BackingField: bool,
            pub _drawInCameras_k__BackingField: bool,
            pub _isFlat_k__BackingField: bool,
            pub _forceGammaRendering_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderChain+DepthOrderedDirtyTracking")]
            pub DepthOrderedDirtyTracking = crate::UnityEngine::UIElements::UIR::RenderChain_DepthOrderedDirtyTracking;
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderChain+VisualChangesProcessor")]
            pub VisualChangesProcessor = crate::UnityEngine::UIElements::UIR::RenderChain_VisualChangesProcessor;
        }
        methods {
            inst fn AllocCommand() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
            inst fn ChildWillBeRemoved(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DrawStats();
            inst fn EnsureFitsDepth(depth: i32);
            inst fn FreeCommand(cmd: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn FreeExtraData(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn FreeExtraMeshes(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn GetFirstElementInPanel(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn GetOrAddExtraData(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::UIR::ExtraRenderChainVEData>;
            inst fn InsertExtraMesh(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>);
            inst fn InsertTexture(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, src: __il::Gc<crate::UnityEngine::Texture>, id: crate::UnityEngine::UIElements::TextureId, isAtlas: bool);
            ctor fn New_BaseVisualElementPanel0(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            ctor fn New_UIRenderDevice_AtlasBase_VectorImageManager1(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>, atlas: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>, vectorImageManager: __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageManager>);
            inst fn OnRenderCommandAdded(command: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn OnRenderCommandsRemoved(firstCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, lastCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn ProcessChanges();
            inst fn Render();
            inst fn RepaintTexturedElements();
            inst fn ResetTextures(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn SerializeCommandsForCameras();
            inst fn UIEOnChildAdded(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnChildRemoving(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnChildrenReordered(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnClippingChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, hierarchical: bool);
            inst fn UIEOnColorChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnDisableRenderingChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnOpacityChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, hierarchical: bool);
            inst fn UIEOnOpacityIdChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnRenderHintsChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnTransformOrSizeChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, transformChanged: bool, clipRectSizeChanged: bool);
            inst fn UIEOnVisualsChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, hierarchical: bool);
            inst fn _ctor_BaseVisualElementPanel0(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>) = ".ctor";
            inst fn _ctor_UIRenderDevice_AtlasBase_VectorImageManager1(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>, atlas: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>, vectorImageManager: __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageManager>) = ".ctor";
            inst fn get_atlas() -> __il::Gc<crate::UnityEngine::UIElements::AtlasBase>;
            inst fn get_device() -> __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>;
            inst fn get_disposed() -> bool;
            inst fn get_drawInCameras() -> bool;
            inst fn get_drawStats() -> bool;
            inst fn get_elementBuilder() -> __il::Gc<crate::UnityEngine::UIElements::UIR::BaseElementBuilder>;
            inst fn get_entryPool() -> __il::Gc<crate::UnityEngine::UIElements::UIR::EntryPool>;
            inst fn get_forceGammaRendering() -> bool;
            inst fn get_isFlat() -> bool;
            inst fn get_jobManager() -> __il::Gc<crate::UnityEngine::UIElements::UIR::JobManager>;
            inst fn get_meshGenerationDeferrer() -> __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer>;
            inst fn get_meshGenerationNodeManager() -> __il::Gc<crate::UnityEngine::UIElements::MeshGenerationNodeManager>;
            inst fn get_meshWriteDataPool() -> __il::Gc<crate::UnityEngine::UIElements::UIR::MeshWriteDataPool>;
            inst fn get_opacityIdAccelerator() -> __il::Gc<crate::UnityEngine::UIElements::UIR::OpacityIdAccelerator>;
            inst fn get_panel() -> __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>;
            inst fn get_statsByRef() -> __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>;
            inst fn get_tempMeshAllocator() -> __il::Gc<crate::UnityEngine::UIElements::UIR::TempMeshAllocatorImpl>;
            inst fn get_vectorImageManager() -> __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageManager>;
            inst fn set_atlas(value: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>);
            inst fn set_device(value: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>);
            inst fn set_disposed(value: bool);
            inst fn set_drawStats(value: bool);
            inst fn set_jobManager(value: __il::Gc<crate::UnityEngine::UIElements::UIR::JobManager>);
            inst fn set_meshGenerationNodeManager(value: __il::Gc<crate::UnityEngine::UIElements::MeshGenerationNodeManager>);
            inst fn set_opacityIdAccelerator(value: __il::Gc<crate::UnityEngine::UIElements::UIR::OpacityIdAccelerator>);
            inst fn set_panel(value: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn set_tempMeshAllocator(value: __il::Gc<crate::UnityEngine::UIElements::UIR::TempMeshAllocatorImpl>);
            inst fn set_vectorImageManager(value: __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageManager>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderChain+DepthOrderedDirtyTracking")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderChain/DepthOrderedDirtyTracking", feature = "UnityEngine+UIElements+UIR+RenderChain+DepthOrderedDirtyTracking")]
    struct RenderChain_DepthOrderedDirtyTracking {
        fields {
            pub heads: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub tails: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::VisualElement>>>,
            pub minDepths: __il::Gc<__il::Il2CppArray<i32>>,
            pub maxDepths: __il::Gc<__il::Il2CppArray<i32>>,
            pub dirtyID: u32,
        }
        methods {
            inst fn ClearDirty(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyTypesInverse: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypes);
            inst fn EnsureFits(maxDepth: i32);
            inst fn RegisterDirty(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyTypes: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypes, dirtyTypeClass: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypeClasses);
            inst fn Reset();
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderChain+VisualChangesProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderChain/VisualChangesProcessor", feature = "UnityEngine+UIElements+UIR+RenderChain+VisualChangesProcessor")]
    class RenderChain_VisualChangesProcessor: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_RenderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>,
            pub m_MeshGenerationContext: __il::Gc<__il::Il2CppObject>,
            pub m_ElementBuilder: __il::Gc<crate::UnityEngine::UIElements::UIR::BaseElementBuilder>,
            pub m_EntryProcessingList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::RenderChain_VisualChangesProcessor_EntryProcessingInfo>>,
            pub m_Processors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::EntryProcessor>>>,
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderChain+VisualChangesProcessor+EntryProcessingInfo")]
            pub EntryProcessingInfo = crate::UnityEngine::UIElements::UIR::RenderChain_VisualChangesProcessor_EntryProcessingInfo;
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderChain+VisualChangesProcessor+VisualsProcessingType")]
            pub VisualsProcessingType = crate::UnityEngine::UIElements::UIR::RenderChain_VisualChangesProcessor_VisualsProcessingType;
        }
        methods {
            inst fn ConvertEntriesToCommands(stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            inst fn DepthFirstOnVisualsChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, hierarchical: bool, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn DoUpdateOpacityId(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>);
            ctor fn New(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>);
            inst fn ProcessOnVisualsChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            inst fn ScheduleMeshGenerationJobs();
            static fn UpdateOpacityId(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>);
            static fn UpdateWorldFlipsWinding(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _ctor(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn get_elementBuilder() -> __il::Gc<crate::UnityEngine::UIElements::UIR::BaseElementBuilder>;
            inst fn get_meshGenerationContext() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+UIR+RenderChain+VisualChangesProcessor+EntryProcessingInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderChain/VisualChangesProcessor/EntryProcessingInfo", feature = "UnityEngine+UIElements+UIR+RenderChain+VisualChangesProcessor+EntryProcessingInfo")]
    struct RenderChain_VisualChangesProcessor_EntryProcessingInfo {
        fields {
            pub visualElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub _cordl_type: crate::UnityEngine::UIElements::UIR::RenderChain_VisualChangesProcessor_VisualsProcessingType,
            pub rootEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+UIR+RenderChain+VisualChangesProcessor+VisualsProcessingType"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderChain/VisualChangesProcessor/VisualsProcessingType")]
    enum RenderChain_VisualChangesProcessor_VisualsProcessingType: i32 {
        Head = 0i32,
        Tail = 1i32,
    }
}
