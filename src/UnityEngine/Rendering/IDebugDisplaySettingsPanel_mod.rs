use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugDisplaySettingsPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IDebugDisplaySettingsPanel", feature = "UnityEngine+Rendering+IDebugDisplaySettingsPanel")]
    interface IDebugDisplaySettingsPanel, contract = IDebugDisplaySettingsPanel_Methods {
        methods {
            virtual(2) fn get_Flags() -> crate::UnityEngine::Rendering::DebugUI_Flags;
            virtual(0) fn get_PanelName() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_Widgets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>>>;
        }
    }
}
