use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsUI")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsUI", feature = "UnityEngine+Rendering+DebugDisplaySettingsUI")]
    class DebugDisplaySettingsUI: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugData,
        }
        fields {
            pub m_DisposablePanels: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable>>>,
            pub m_Settings: __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettings>,
        }
        methods {
            inst fn GetReset() -> __il::Gc<crate::System::Action>;
            ctor fn New();
            inst fn RegisterDebug(settings: __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettings>);
            inst fn Reset();
            inst fn UnregisterDebug();
            inst fn _ctor() = ".ctor";
        }
    }
}
