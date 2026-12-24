use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugDisplaySettingsQuery")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IDebugDisplaySettingsQuery", feature = "UnityEngine+Rendering+IDebugDisplaySettingsQuery")]
    interface IDebugDisplaySettingsQuery, contract = IDebugDisplaySettingsQuery_Methods {
        methods {
            virtual(3) fn TryGetScreenClearColor(color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
            virtual(0) fn get_AreAnySettingsActive() -> bool;
            virtual(2) fn get_IsLightingActive() -> bool;
            virtual(1) fn get_IsPostProcessingAllowed() -> bool;
        }
    }
}
