use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IPanelRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IPanelRenderer", feature = "UnityEngine+UIElements+IPanelRenderer")]
    interface IPanelRenderer, contract = IPanelRenderer_Methods {
        methods {
            virtual(6) fn Render();
            virtual(5) fn Reset();
            virtual(0) fn get_forceGammaRendering() -> bool;
            virtual(2) fn get_vertexBudget() -> u32;
            virtual(1) fn set_forceGammaRendering(value: bool);
            virtual(4) fn set_textureSlotCount(value: crate::UnityEngine::UIElements::TextureSlotCount);
            virtual(3) fn set_vertexBudget(value: u32);
        }
    }
}
