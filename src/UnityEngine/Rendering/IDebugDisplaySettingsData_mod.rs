use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugDisplaySettingsData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IDebugDisplaySettingsData", feature = "UnityEngine+Rendering+IDebugDisplaySettingsData")]
    interface IDebugDisplaySettingsData, contract = IDebugDisplaySettingsData_Methods {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        methods {
            virtual(0) fn CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable>;
            virtual(1) fn Reset();
        }
    }
}
