use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IDebugDisplaySettingsPanelDisposable", feature = "UnityEngine+Rendering+IDebugDisplaySettingsPanelDisposable")]
    interface IDebugDisplaySettingsPanelDisposable, contract = IDebugDisplaySettingsPanelDisposable_Methods {
        implements {
            crate::System::IDisposable,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsPanel,
        }
    }
}
