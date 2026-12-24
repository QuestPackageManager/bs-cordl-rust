use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeManager", feature = "UnityEngine+UIElements+UIR+RenderTreeManager")]
    class RenderTreeManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Compositor: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor>,
            pub m_VisualChangesProcessor: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager_VisualChangesProcessor>,
            pub m_CommandPool: __il::Gc<crate::UnityEngine::UIElements::UIR::LinkedPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>>>,
            pub m_ExtraDataPool: __il::Gc<crate::UnityEngine::UIElements::UIR::LinkedPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::ExtraRenderData>>>,
            pub m_MeshHandleNodePool: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNodePool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>>>,
            pub m_GraphicEntryPool: __il::Gc<crate::UnityEngine::UIElements::UIR::BasicNodePool_1<crate::UnityEngine::UIElements::UIR::GraphicEntry>>,
            pub m_ExtraData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, __il::Gc<crate::UnityEngine::UIElements::UIR::ExtraRenderData>>>,
            pub m_InsertionList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::RenderTreeManager_ElementInsertionData>>,
            pub m_MeshGenerationDeferrer: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshGenerationDeferrer>,
            pub m_DefaultMat: __il::Gc<crate::UnityEngine::Material>,
            pub m_BlockDirtyRegistration: bool,
            pub m_Stats: crate::UnityEngine::UIElements::UIR::ChainBuilderStats,
            pub m_StatsElementsAdded: u32,
            pub m_StatsElementsRemoved: u32,
            pub m_TextureRegistry: __il::Gc<crate::UnityEngine::UIElements::TextureRegistry>,
            pub _opacityIdAccelerator_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::OpacityIdAccelerator>,
            pub m_RenderDataPool: __il::Gc<crate::UnityEngine::Pool::ObjectPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>>>,
            pub m_RenderTreePool: __il::Gc<crate::UnityEngine::Pool::ObjectPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>>>,
            pub _blockDirtyRegistration_k__BackingField: bool,
            pub _textureSlotCount_k__BackingField: crate::UnityEngine::UIElements::TextureSlotCount,
            pub _disposed_k__BackingField: bool,
            pub m_RootRenderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>,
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
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderTreeManager+ElementInsertionData")]
            pub ElementInsertionData = crate::UnityEngine::UIElements::UIR::RenderTreeManager_ElementInsertionData;
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderTreeManager+VisualChangesProcessor")]
            pub VisualChangesProcessor = crate::UnityEngine::UIElements::UIR::RenderTreeManager_VisualChangesProcessor;
        }
        methods {
            inst fn AllocCommand() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
            inst fn CancelInsertion(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn DepthFirstProcessChanges(renderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>);
            inst fn DepthFirstRepaintTextured_RenderData1(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>) = "DepthFirstRepaintTextured";
            inst fn DepthFirstRepaintTextured_RenderTree0(renderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>) = "DepthFirstRepaintTextured";
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DrawStats();
            inst fn FreeCommand(cmd: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn FreeExtraData(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            inst fn FreeExtraMeshes(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            inst fn GetOrAddExtraData(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>) -> __il::Gc<crate::UnityEngine::UIElements::UIR::ExtraRenderData>;
            inst fn GetPooledRenderData() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>;
            inst fn GetPooledRenderTree(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, rootRenderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>) -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>;
            inst fn InsertExtraMesh(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>);
            inst fn InsertTexture(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, src: __il::Gc<crate::UnityEngine::Texture>, id: crate::UnityEngine::UIElements::TextureId, isAtlas: bool);
            inst fn InsertVectorImage(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, vi: __il::Gc<crate::UnityEngine::UIElements::VectorImage>);
            ctor fn New(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn ProcessChanges();
            inst fn ProcessChildAdded(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn RegisterDirty(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyTypes: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypes, dirtyClasses: crate::UnityEngine::UIElements::UIR::RenderDataDirtyTypeClasses);
            inst fn RenderNestedTrees();
            inst fn RenderRootTree();
            inst fn RenderSingleTree(renderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>, nestedTreeRT: __il::Gc<crate::UnityEngine::RenderTexture>, nestedTreeViewport: crate::UnityEngine::RectInt, bounds: crate::UnityEngine::Rect);
            inst fn RepaintTexturedElements();
            inst fn ResetGraphicEntries(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            inst fn ReturnPoolRenderData(data: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            inst fn ReturnPoolRenderTree(tree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>);
            static fn ReverseDepthFirstDisposeRenderTrees(renderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>);
            inst fn SerializeRootTreeCommands();
            inst fn UIEOnChildAdded(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnChildRemoving(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnChildrenReordered(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnClippingChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, hierarchical: bool);
            inst fn UIEOnColorChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnDisableRenderingChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnOpacityChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, hierarchical: bool);
            inst fn UIEOnRenderHintsChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn UIEOnTransformOrSizeChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, transformChanged: bool, clipRectSizeChanged: bool);
            inst fn UIEOnVisualsChanged(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, hierarchical: bool);
            inst fn _ctor(panel: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>) = ".ctor";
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
            inst fn get_statsByRef() -> crate::UnityEngine::UIElements::UIR::ChainBuilderStats as __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>;
            inst fn get_tempMeshAllocator() -> __il::Gc<crate::UnityEngine::UIElements::UIR::TempMeshAllocatorImpl>;
            inst fn get_textureRegistry() -> __il::Gc<crate::UnityEngine::UIElements::TextureRegistry>;
            inst fn get_textureSlotCount() -> crate::UnityEngine::UIElements::TextureSlotCount;
            inst fn get_vectorImageManager() -> __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageManager>;
            inst fn get_visualChangesProcessor() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager_VisualChangesProcessor>;
            inst fn set_atlas(value: __il::Gc<crate::UnityEngine::UIElements::AtlasBase>);
            inst fn set_device(value: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>);
            inst fn set_disposed(value: bool);
            inst fn set_drawStats(value: bool);
            inst fn set_jobManager(value: __il::Gc<crate::UnityEngine::UIElements::UIR::JobManager>);
            inst fn set_meshGenerationNodeManager(value: __il::Gc<crate::UnityEngine::UIElements::MeshGenerationNodeManager>);
            inst fn set_opacityIdAccelerator(value: __il::Gc<crate::UnityEngine::UIElements::UIR::OpacityIdAccelerator>);
            inst fn set_panel(value: __il::Gc<crate::UnityEngine::UIElements::BaseVisualElementPanel>);
            inst fn set_rootRenderTree(value: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>);
            inst fn set_tempMeshAllocator(value: __il::Gc<crate::UnityEngine::UIElements::UIR::TempMeshAllocatorImpl>);
            inst fn set_textureSlotCount(value: crate::UnityEngine::UIElements::TextureSlotCount);
            inst fn set_vectorImageManager(value: __il::Gc<crate::UnityEngine::UIElements::UIR::VectorImageManager>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeManager+ElementInsertionData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeManager/ElementInsertionData", feature = "UnityEngine+UIElements+UIR+RenderTreeManager+ElementInsertionData")]
    struct RenderTreeManager_ElementInsertionData {
        fields {
            pub element: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub canceled: bool,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeManager+VisualChangesProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeManager/VisualChangesProcessor", feature = "UnityEngine+UIElements+UIR+RenderTreeManager+VisualChangesProcessor")]
    class RenderTreeManager_VisualChangesProcessor: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_RenderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>,
            pub m_MeshGenerationContext: __il::Gc<__il::Il2CppObject>,
            pub m_ElementBuilder: __il::Gc<crate::UnityEngine::UIElements::UIR::BaseElementBuilder>,
            pub m_EntryProcessingList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::RenderTreeManager_VisualChangesProcessor_EntryProcessingInfo>>,
            pub m_Processors: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::EntryProcessor>>>,
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderTreeManager+VisualChangesProcessor+EntryProcessingInfo")]
            pub EntryProcessingInfo = crate::UnityEngine::UIElements::UIR::RenderTreeManager_VisualChangesProcessor_EntryProcessingInfo;
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderTreeManager+VisualChangesProcessor+VisualsProcessingType")]
            pub VisualsProcessingType = crate::UnityEngine::UIElements::UIR::RenderTreeManager_VisualChangesProcessor_VisualsProcessingType;
        }
        methods {
            inst fn ConvertEntriesToCommands(stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            inst fn DepthFirstOnVisualsChanged(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, hierarchical: bool, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            static fn DoUpdateOpacityId(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>);
            ctor fn New(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>);
            inst fn ProcessOnVisualsChanged(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            inst fn ScheduleMeshGenerationJobs();
            static fn UpdateOpacityId(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>);
            static fn UpdateWorldFlipsWinding(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            inst fn _ctor(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn get_elementBuilder() -> __il::Gc<crate::UnityEngine::UIElements::UIR::BaseElementBuilder>;
            inst fn get_meshGenerationContext() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeManager+VisualChangesProcessor+EntryProcessingInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeManager/VisualChangesProcessor/EntryProcessingInfo", feature = "UnityEngine+UIElements+UIR+RenderTreeManager+VisualChangesProcessor+EntryProcessingInfo")]
    struct RenderTreeManager_VisualChangesProcessor_EntryProcessingInfo {
        fields {
            pub renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub _cordl_type: crate::UnityEngine::UIElements::UIR::RenderTreeManager_VisualChangesProcessor_VisualsProcessingType,
            pub rootEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeManager+VisualChangesProcessor+VisualsProcessingType"
)]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeManager/VisualChangesProcessor/VisualsProcessingType")]
    enum RenderTreeManager_VisualChangesProcessor_VisualsProcessingType: i32 {
        Head = 0i32,
        Tail = 1i32,
    }
}
