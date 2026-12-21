use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelClearSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelClearSettings", feature = "UnityEngine+UIElements+PanelClearSettings")]
    struct PanelClearSettings {
        fields {
            pub clearDepthStencil: bool,
            pub clearColor: bool,
            pub color: crate::UnityEngine::Color,
        }
    }
}
