use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsLighting", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting")]
    class DebugDisplaySettingsLighting: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsData,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        fields {
            pub _lightingDebugMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugLightingMode,
            pub _lightingFeatureFlags_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugLightingFeatureFlags,
            pub _hdrDebugMode_k__BackingField: crate::UnityEngine::Rendering::Universal::HDRDebugMode,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting+SettingsPanel")]
            pub SettingsPanel = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting_SettingsPanel;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting+Strings")]
            pub Strings = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting_Strings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting+WidgetFactory")]
            pub WidgetFactory = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting_WidgetFactory;
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IDebugDisplaySettingsData_CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable> = "UnityEngine.Rendering.IDebugDisplaySettingsData.CreatePanel";
            inst fn _ctor() = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
            inst fn get_IsLightingActive() -> bool;
            inst fn get_IsPostProcessingAllowed() -> bool;
            inst fn get_hdrDebugMode() -> crate::UnityEngine::Rendering::Universal::HDRDebugMode;
            inst fn get_lightingDebugMode() -> crate::UnityEngine::Rendering::Universal::DebugLightingMode;
            inst fn get_lightingFeatureFlags() -> crate::UnityEngine::Rendering::Universal::DebugLightingFeatureFlags;
            inst fn set_hdrDebugMode(value: crate::UnityEngine::Rendering::Universal::HDRDebugMode);
            inst fn set_lightingDebugMode(value: crate::UnityEngine::Rendering::Universal::DebugLightingMode);
            inst fn set_lightingFeatureFlags(value: crate::UnityEngine::Rendering::Universal::DebugLightingFeatureFlags);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting+SettingsPanel"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsLighting/SettingsPanel", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting+SettingsPanel")]
    class DebugDisplaySettingsLighting_SettingsPanel: crate::UnityEngine::Rendering::DebugDisplaySettingsPanel_1<__il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting>> {
        methods {
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting>);
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting+Strings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsLighting/Strings", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting+Strings")]
    class DebugDisplaySettingsLighting_Strings: __il::Il2CppObject {}
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting+WidgetFactory"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsLighting/WidgetFactory", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsLighting+WidgetFactory")]
    class DebugDisplaySettingsLighting_WidgetFactory: __il::Il2CppObject {
        methods {
            static fn CreateHDRDebugMode(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateLightingDebugMode(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateLightingFeatures(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
        }
    }
}
