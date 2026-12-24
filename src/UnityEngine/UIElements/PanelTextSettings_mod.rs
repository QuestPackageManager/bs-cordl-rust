use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PanelTextSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PanelTextSettings", feature = "UnityEngine+UIElements+PanelTextSettings")]
    class PanelTextSettings: crate::UnityEngine::TextCore::Text::TextSettings, marker = UnityObject {
        methods {
            static fn InitializeDefaultPanelTextSettingsIfNull();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_defaultPanelTextSettings() -> __il::Gc<crate::UnityEngine::UIElements::PanelTextSettings>;
        }
    }
}
