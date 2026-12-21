use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+RenderEvents")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "RenderEvents", feature = "UnityEngine+UIElements+UIR+RenderEvents")]
    class RenderEvents: __il::Il2CppObject {
        methods {
            static fn DepthFirstOnChildAdded(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, parent: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, index: i32, resetState: bool) -> u32;
            static fn DepthFirstOnChildRemoving(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> u32;
            static fn DepthFirstOnClippingChanged(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, parent: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, hierarchical: bool, isRootOfChange: bool, isPendingHierarchicalRepaint: bool, inheritedClipRectIDChanged: bool, inheritedMaskingChanged: bool, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn DepthFirstOnOpacityChanged(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, parentCompositeOpacity: f32, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, hierarchical: bool, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>, isDoingFullVertexRegeneration: bool);
            static fn DepthFirstOnTransformOrSizeChanged(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, parent: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>, isAncestorOfChangeSkinned: bool, transformChanged: bool, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn DetermineSelfClipMethod(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> crate::UnityEngine::UIElements::UIR::ClipMethod;
            static fn GetClipRectIDClipInfo(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> crate::UnityEngine::Vector4;
            static fn GetLastDeepestChild(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            static fn GetTransformIDTransformInfo(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> crate::UnityEngine::Matrix4x4;
            static fn InitColorIDs(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn NeedsColorID(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn NeedsTextCoreSettings(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn NeedsTransformID(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn NudgeVerticesToNewSpace(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>) -> bool;
            static fn OnColorChanged(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn PrepareNudgeVertices(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>, mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>, src: __il::ByRefMut<crate::System::IntPtr>, dst: __il::ByRefMut<crate::System::IntPtr>, count: __il::ByRefMut<i32>);
            static fn ProcessOnClippingChanged(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn ProcessOnColorChanged(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn ProcessOnOpacityChanged(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn ProcessOnTransformOrSizeChanged(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, dirtyID: u32, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            static fn SetColorValues(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            static fn UpdateLocalFlipsWinding(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn UpdateTextCoreSettings(renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>) -> bool;
            static fn UpdateZeroScaling(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
        }
    }
}
