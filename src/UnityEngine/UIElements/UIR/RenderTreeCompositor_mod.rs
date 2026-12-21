use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeCompositor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeCompositor", feature = "UnityEngine+UIElements+UIR+RenderTreeCompositor")]
    class RenderTreeCompositor: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_RenderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>,
            pub m_RootOperation: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>,
            pub m_AllocatedTextures: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::RenderTexture>>>,
            pub m_Block: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub m_DrawOperationPool: __il::Gc<crate::UnityEngine::UIElements::ObjectPool_1<__il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>>>,
            pub _disposed_k__BackingField: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderTreeCompositor+DrawOperation")]
            pub DrawOperation = crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation;
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderTreeCompositor+DrawOperationType")]
            pub DrawOperationType = crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperationType;
        }
        methods {
            inst fn AddChildrenOperations_DepthFirst(parentOperation: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>, renderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>);
            inst fn ApplyEffectParameters(effect: crate::UnityEngine::UIElements::PostProcessingPass, filter: crate::UnityEngine::UIElements::FilterFunction, source: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, readsGamma: bool);
            inst fn AssignTextureIds_DepthFirst(op: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>);
            inst fn BuildDrawOperationTree(rootRenderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>);
            inst fn CleanupOperationTree();
            inst fn CleanupOperation_PostOrder(op: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn ExecuteDrawOperation_PostOrder(op: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>);
            static fn GetReadMargins(effect: crate::UnityEngine::UIElements::PostProcessingPass, func: crate::UnityEngine::UIElements::FilterFunction) -> crate::UnityEngine::UIElements::PostProcessingMargins;
            static fn GetWriteMargins(effect: crate::UnityEngine::UIElements::PostProcessingPass, func: crate::UnityEngine::UIElements::FilterFunction) -> crate::UnityEngine::UIElements::PostProcessingMargins;
            ctor fn New(owner: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>);
            inst fn RenderNestedPasses();
            inst fn Update(rootRenderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>);
            inst fn UpdateDrawBounds_PostOrder(op: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>);
            inst fn _ctor(owner: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeCompositor+DrawOperation")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeCompositor/DrawOperation", feature = "UnityEngine+UIElements+UIR+RenderTreeCompositor+DrawOperation")]
    class RenderTreeCompositor_DrawOperation: __il::Il2CppObject {
        fields {
            pub m_Type: crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperationType,
            pub m_VisualElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_RenderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>,
            pub m_FilterPass: crate::UnityEngine::UIElements::PostProcessingPass,
            pub m_FilterPassIndex: i32,
            pub m_Filter: crate::UnityEngine::UIElements::FilterFunction,
            pub bounds: crate::UnityEngine::RectInt,
            pub drawSourceBounds: crate::UnityEngine::RectInt,
            pub drawSourceTexOffsets: crate::UnityEngine::Vector4,
            pub dstAtlasBlock: crate::UnityEngine::UIElements::UIR::RenderTreeAtlas_AtlasBlock,
            pub dstTextureId: crate::UnityEngine::UIElements::TextureId,
            pub parent: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>,
            pub firstChild: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>,
            pub lastChild: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>,
            pub prevSibling: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>,
            pub nextSibling: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>,
        }
        methods {
            inst fn AddChild(op: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperation>);
            inst fn InitPointers();
            inst fn Init_RenderTree1(renderTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>) = "Init";
            inst fn Init_VisualElement_ByRef_i32_FilterFunction0(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, filterPass: __il::ByRef<crate::UnityEngine::UIElements::PostProcessingPass>, filterPassIndex: i32, filter: crate::UnityEngine::UIElements::FilterFunction) = "Init";
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_FilterPass() -> crate::UnityEngine::UIElements::PostProcessingPass;
            inst fn get_FilterPassIndex() -> i32;
            inst fn get_filter() -> crate::UnityEngine::UIElements::FilterFunction;
            inst fn get_renderTree() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>;
            inst fn get_type() -> crate::UnityEngine::UIElements::UIR::RenderTreeCompositor_DrawOperationType;
            inst fn get_visualElement() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTreeCompositor+DrawOperationType")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTreeCompositor/DrawOperationType")]
    enum RenderTreeCompositor_DrawOperationType: i32 {
        Effect = 2i32,
        RenderTree = 1i32,
        Undefined = 0i32,
    }
}
