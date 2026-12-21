use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsRenderGraph")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsRenderGraph", feature = "UnityEngine+Rendering+DebugDisplaySettingsRenderGraph")]
    class DebugDisplaySettingsRenderGraph: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsData,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+DebugDisplaySettingsRenderGraph+SettingsPanel")]
            pub SettingsPanel = crate::UnityEngine::Rendering::DebugDisplaySettingsRenderGraph_SettingsPanel;
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IDebugDisplaySettingsData_CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable> = "UnityEngine.Rendering.IDebugDisplaySettingsData.CreatePanel";
            inst fn _ctor() = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DebugDisplaySettingsRenderGraph+SettingsPanel")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DebugDisplaySettingsRenderGraph/SettingsPanel", feature = "UnityEngine+Rendering+DebugDisplaySettingsRenderGraph+SettingsPanel")]
    class DebugDisplaySettingsRenderGraph_SettingsPanel: crate::UnityEngine::Rendering::DebugDisplaySettingsPanel {
        methods {
            ctor fn New(_cordl__: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsRenderGraph>);
            inst fn _ctor(_cordl__: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsRenderGraph>) = ".ctor";
            virtual(8) fn get_PanelName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
