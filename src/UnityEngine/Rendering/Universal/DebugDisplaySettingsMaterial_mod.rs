use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsMaterial", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial")]
    class DebugDisplaySettingsMaterial: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsData,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        fields {
            pub m_AlbedoDebugValidationPresetData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_AlbedoDebugValidationPresetData>>,
            pub m_AlbedoValidationPreset: crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_AlbedoDebugValidationPreset,
            pub _albedoMinLuminance_k__BackingField: f32,
            pub _albedoMaxLuminance_k__BackingField: f32,
            pub m_AlbedoHueTolerance: f32,
            pub m_AlbedoSaturationTolerance: f32,
            pub _albedoCompareColor_k__BackingField: crate::UnityEngine::Color,
            pub _metallicMinValue_k__BackingField: f32,
            pub _metallicMaxValue_k__BackingField: f32,
            pub _renderingLayersSelectedLight_k__BackingField: bool,
            pub _selectedLightShadowLayerMask_k__BackingField: bool,
            pub _renderingLayerMask_k__BackingField: u32,
            pub debugRenderingLayersColors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub _materialValidationMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugMaterialValidationMode,
            pub _materialDebugMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugMaterialMode,
            pub _vertexAttributeDebugMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugVertexAttributeMode,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+AlbedoDebugValidationPreset")]
            pub AlbedoDebugValidationPreset = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_AlbedoDebugValidationPreset;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+AlbedoDebugValidationPresetData")]
            pub AlbedoDebugValidationPresetData = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_AlbedoDebugValidationPresetData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+SettingsPanel")]
            pub SettingsPanel = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+Strings")]
            pub Strings = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_Strings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+WidgetFactory")]
            pub WidgetFactory = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_WidgetFactory;
        }
        methods {
            inst fn GetDebugLightLayersMask() -> u32;
            ctor fn New();
            inst fn UnityEngine_Rendering_IDebugDisplaySettingsData_CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable> = "UnityEngine.Rendering.IDebugDisplaySettingsData.CreatePanel";
            inst fn _ctor() = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
            inst fn get_IsLightingActive() -> bool;
            inst fn get_IsPostProcessingAllowed() -> bool;
            inst fn get_albedoCompareColor() -> crate::UnityEngine::Color;
            inst fn get_albedoHueTolerance() -> f32;
            inst fn get_albedoMaxLuminance() -> f32;
            inst fn get_albedoMinLuminance() -> f32;
            inst fn get_albedoSaturationTolerance() -> f32;
            inst fn get_albedoValidationPreset() -> crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_AlbedoDebugValidationPreset;
            inst fn get_materialDebugMode() -> crate::UnityEngine::Rendering::Universal::DebugMaterialMode;
            inst fn get_materialValidationMode() -> crate::UnityEngine::Rendering::Universal::DebugMaterialValidationMode;
            inst fn get_metallicMaxValue() -> f32;
            inst fn get_metallicMinValue() -> f32;
            inst fn get_renderingLayerMask() -> u32;
            inst fn get_renderingLayersSelectedLight() -> bool;
            inst fn get_selectedLightShadowLayerMask() -> bool;
            inst fn get_vertexAttributeDebugMode() -> crate::UnityEngine::Rendering::Universal::DebugVertexAttributeMode;
            inst fn set_albedoCompareColor(value: crate::UnityEngine::Color);
            inst fn set_albedoHueTolerance(value: f32);
            inst fn set_albedoMaxLuminance(value: f32);
            inst fn set_albedoMinLuminance(value: f32);
            inst fn set_albedoSaturationTolerance(value: f32);
            inst fn set_albedoValidationPreset(value: crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_AlbedoDebugValidationPreset);
            inst fn set_materialDebugMode(value: crate::UnityEngine::Rendering::Universal::DebugMaterialMode);
            inst fn set_materialValidationMode(value: crate::UnityEngine::Rendering::Universal::DebugMaterialValidationMode);
            inst fn set_metallicMaxValue(value: f32);
            inst fn set_metallicMinValue(value: f32);
            inst fn set_renderingLayerMask(value: u32);
            inst fn set_renderingLayersSelectedLight(value: bool);
            inst fn set_selectedLightShadowLayerMask(value: bool);
            inst fn set_vertexAttributeDebugMode(value: crate::UnityEngine::Rendering::Universal::DebugVertexAttributeMode);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+AlbedoDebugValidationPreset"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsMaterial/AlbedoDebugValidationPreset")]
    enum DebugDisplaySettingsMaterial_AlbedoDebugValidationPreset: i32 {
        BlackAcrylicPaint = 1i32,
        BlueSky = 12i32,
        Custom = 14i32,
        DarkSoil = 2i32,
        DefaultLuminance = 0i32,
        DryClaySoil = 4i32,
        DrySand = 8i32,
        Foliage = 13i32,
        FreshSnow = 11i32,
        GreenGrass = 5i32,
        NewConcrete = 9i32,
        OldConcrete = 6i32,
        RedClayTile = 7i32,
        WhiteAcrylicPaint = 10i32,
        WornAsphalt = 3i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+AlbedoDebugValidationPresetData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsMaterial/AlbedoDebugValidationPresetData", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+AlbedoDebugValidationPresetData")]
    struct DebugDisplaySettingsMaterial_AlbedoDebugValidationPresetData {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub color: crate::UnityEngine::Color,
            pub minLuminance: f32,
            pub maxLuminance: f32,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+SettingsPanel"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsMaterial/SettingsPanel", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+SettingsPanel")]
    class DebugDisplaySettingsMaterial_SettingsPanel: crate::UnityEngine::Rendering::DebugDisplaySettingsPanel_1<__il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial>> {
        methods {
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial>);
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+Strings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsMaterial/Strings", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+Strings")]
    class DebugDisplaySettingsMaterial_Strings: __il::Il2CppObject {
        consts {
            AlbedoSettingsContainerName: &'static str = "Albedo Settings";
            MetallicSettingsContainerName: &'static str = "Metallic Settings";
            RenderingLayerMasksSettingsContainerName: &'static str = "Rendering Layer Masks Settings";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+WidgetFactory"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsMaterial/WidgetFactory", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsMaterial+WidgetFactory")]
    class DebugDisplaySettingsMaterial_WidgetFactory: __il::Il2CppObject {
        methods {
            static fn CreateAlbedoCustomColor(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateAlbedoHueTolerance(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateAlbedoMaxLuminance(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateAlbedoMinLuminance(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateAlbedoPreset(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateAlbedoSaturationTolerance(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateFilterRenderingLayerMasks(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_RenderingLayerField>;
            static fn CreateMaterialOverride(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMaterialValidationMode(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMetallicMaxValue(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMetallicMinValue(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateRenderingLayersSelectedLight(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateSelectedLightShadowLayerMask(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateVertexAttribute(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
        }
    }
}
