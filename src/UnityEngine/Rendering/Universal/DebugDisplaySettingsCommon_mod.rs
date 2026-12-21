use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsCommon")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsCommon", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsCommon")]
    class DebugDisplaySettingsCommon: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsData,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsCommon+SettingsPanel")]
            pub SettingsPanel = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsCommon_SettingsPanel;
        }
        methods {
            inst fn CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsCommon+SettingsPanel"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsCommon/SettingsPanel", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsCommon+SettingsPanel")]
    class DebugDisplaySettingsCommon_SettingsPanel: crate::UnityEngine::Rendering::DebugDisplaySettingsPanel {
        consts {
            k_GoToSectionString: &'static str = "Go to Section...";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(10) fn get_Flags() -> crate::UnityEngine::Rendering::DebugUI_Flags;
        }
    }
}
