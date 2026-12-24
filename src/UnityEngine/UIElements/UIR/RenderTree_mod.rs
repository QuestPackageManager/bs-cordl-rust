use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTree")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTree", feature = "UnityEngine+UIElements+UIR+RenderTree")]
    class RenderTree: __il::Il2CppObject {
        fields {
            pub m_RenderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>,
            pub m_DirtyTracker: crate::UnityEngine::UIElements::UIR::DepthOrderedDirtyTracking,
            pub m_FirstCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub m_RootRenderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>,
            pub quadTextureId: crate::UnityEngine::UIElements::TextureId,
            pub quadRect: crate::UnityEngine::RectInt,
            pub quadUVRect: crate::UnityEngine::Rect,
            pub m_GCHandlePool: __il::Gc<crate::UnityEngine::UIElements::UIR::GCHandlePool>,
            pub parent: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>,
            pub firstChild: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>,
            pub nextSibling: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>,
            pub m_AllowedDirtyClasses: crate::UnityEngine::UIElements::UIR::RenderTree_AllowedClasses,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+RenderTree+AllowedClasses")]
            pub AllowedClasses = crate::UnityEngine::UIElements::UIR::RenderTree_AllowedClasses;
        }
        methods {
            inst fn ChildWillBeRemoved(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            inst fn DepthFirstResetTextures(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            inst fn Dispose();
            inst fn Init(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, rootRenderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            ctor fn New();
            inst fn OnRenderCommandAdded(command: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn OnRenderCommandsRemoved(firstCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>, lastCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn OnRenderDataOpacityIdChanged(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            inst fn OnRenderDataTransformOrSizeChanged(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, transformChanged: bool, clipRectSizeChanged: bool);
            inst fn OnRenderDataVisualsChanged(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, hierarchical: bool);
            inst fn ProcessChanges(stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_dirtyTracker() -> crate::UnityEngine::UIElements::UIR::DepthOrderedDirtyTracking as __il::ByRefMut<crate::UnityEngine::UIElements::UIR::DepthOrderedDirtyTracking>;
            inst fn get_firstCommand() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
            inst fn get_isRootRenderTree() -> bool;
            inst fn get_renderTreeManager() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>;
            inst fn get_rootRenderData() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderTree+AllowedClasses")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderTree/AllowedClasses")]
    enum RenderTree_AllowedClasses: i32 {
        All = 31i32,
        Clipping = 1i32,
        Color = 4i32,
        Opacity = 2i32,
        TransformSize = 8i32,
        Visuals = 16i32,
    }
}
