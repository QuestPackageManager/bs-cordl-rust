use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+IRuntimePanelComponent")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "IRuntimePanelComponent", feature = "UnityEngine+UIElements+IRuntimePanelComponent")]
    interface IRuntimePanelComponent {
        methods {
            virtual(0) fn set_panel(value: __il::Gc<crate::UnityEngine::UIElements::IPanel>);
        }
    }
}
