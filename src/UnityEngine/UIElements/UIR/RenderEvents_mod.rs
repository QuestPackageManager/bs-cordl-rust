use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderEvents")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderEvents", feature = "UnityEngine+UIElements+UIR+RenderEvents")]
    class RenderEvents: __il::Il2CppObject {
        methods {
            static fn DepthFirstOnChildAdded(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, parent: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32) -> u32;
            static fn DepthFirstOnClippingChanged(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, parentRenderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, hierarchical: bool, isRootOfChange: bool, isPendingHierarchicalRepaint: bool, inheritedClipRectIDChanged: bool, inheritedMaskingChanged: bool, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn DepthFirstOnElementRemoving(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> u32;
            static fn DepthFirstOnOpacityChanged(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, parentCompositeOpacity: f32, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, hierarchical: bool, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>, isDoingFullVertexRegeneration: bool);
            static fn DepthFirstOnTransformOrSizeChanged(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>, isAncestorOfChangeSkinned: bool, transformChanged: bool, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn DepthFirstRemoveRenderData(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            static fn DetermineSelfClipMethod(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>) -> crate::UnityEngine::UIElements::UIR::ClipMethod;
            static fn DisconnectRenderTreeFromParent(parentTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>, nestedTree: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTree>);
            static fn DisconnectSubTree(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            static fn DoDepthFirstRemoveRenderData(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            static fn GetClipRectIDClipInfo(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>) -> crate::UnityEngine::Vector4;
            static fn GetTransformIDTransformInfo(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>) -> crate::UnityEngine::Matrix4x4;
            static fn InitColorIDs(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn NeedsColorID(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn NeedsTextCoreSettings(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn NeedsTransformID(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn NudgeVerticesToNewSpace(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>) -> bool;
            static fn OnColorChanged(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn PrepareNudgeVertices(device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>, mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>, src: __il::ByRefMut<crate::System::IntPtr>, dst: __il::ByRefMut<crate::System::IntPtr>, count: __il::ByRefMut<i32>);
            static fn ProcessOnClippingChanged(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn ProcessOnColorChanged(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn ProcessOnOpacityChanged(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn ProcessOnTransformOrSizeChanged(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn ResetRenderData(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
            static fn SetColorValues(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn UpdateLocalFlipsWinding(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>) -> bool;
            static fn UpdateTextCoreSettings(renderTreeManager: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderTreeManager>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn UpdateZeroScaling(renderData: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderData>);
        }
    }
}
