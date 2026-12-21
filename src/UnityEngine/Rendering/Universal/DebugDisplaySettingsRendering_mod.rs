use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsRendering", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering")]
    class DebugDisplaySettingsRendering: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDebugDisplaySettingsData,
            crate::UnityEngine::Rendering::IDebugDisplaySettingsQuery,
        }
        fields {
            pub m_WireframeMode: crate::UnityEngine::Rendering::Universal::DebugWireframeMode,
            pub m_Overdraw: bool,
            pub m_OverdrawMode: crate::UnityEngine::Rendering::Universal::DebugOverdrawMode,
            pub _maxOverdrawCount_k__BackingField: i32,
            pub _fullScreenDebugMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugFullScreenMode,
            pub _stpDebugViewIndex_k__BackingField: i32,
            pub _fullScreenDebugModeOutputSizeScreenPercent_k__BackingField: i32,
            pub _sceneOverrideMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugSceneOverrideMode,
            pub _mipInfoMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugMipInfoMode,
            pub _mipDebugStatusShowCode_k__BackingField: bool,
            pub _mipDebugStatusMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugMipMapStatusMode,
            pub _mipDebugOpacity_k__BackingField: f32,
            pub _mipDebugRecentUpdateCooldown_k__BackingField: f32,
            pub _mipDebugMaterialTextureSlot_k__BackingField: i32,
            pub _showInfoForAllSlots_k__BackingField: bool,
            pub _mipDebugTerrainTexture_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugMipMapModeTerrainTexture,
            pub _postProcessingDebugMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugPostProcessingMode,
            pub _enableMsaa_k__BackingField: bool,
            pub _enableHDR_k__BackingField: bool,
            pub _taaDebugMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_TaaDebugMode,
            pub _validationMode_k__BackingField: crate::UnityEngine::Rendering::Universal::DebugValidationMode,
            pub _validationChannels_k__BackingField: crate::UnityEngine::Rendering::Universal::PixelValidationChannels,
            pub _validationRangeMin_k__BackingField: f32,
            pub _validationRangeMax_k__BackingField: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+SettingsPanel")]
            pub SettingsPanel = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+Strings")]
            pub Strings = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_Strings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+TaaDebugMode")]
            pub TaaDebugMode = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_TaaDebugMode;
            #[cfg(feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+WidgetFactory")]
            pub WidgetFactory = crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_WidgetFactory;
        }
        methods {
            ctor fn New();
            inst fn TryGetScreenClearColor(color: __il::ByRefMut<crate::UnityEngine::Color>) -> bool;
            inst fn UnityEngine_Rendering_IDebugDisplaySettingsData_CreatePanel() -> __il::Gc<crate::UnityEngine::Rendering::IDebugDisplaySettingsPanelDisposable> = "UnityEngine.Rendering.IDebugDisplaySettingsData.CreatePanel";
            inst fn UpdateDebugSceneOverrideMode();
            inst fn _ctor() = ".ctor";
            inst fn get_AreAnySettingsActive() -> bool;
            inst fn get_IsLightingActive() -> bool;
            inst fn get_IsPostProcessingAllowed() -> bool;
            inst fn get_canAggregateData() -> bool;
            inst fn get_enableHDR() -> bool;
            inst fn get_enableMsaa() -> bool;
            inst fn get_fullScreenDebugMode() -> crate::UnityEngine::Rendering::Universal::DebugFullScreenMode;
            inst fn get_fullScreenDebugModeOutputSizeScreenPercent() -> i32;
            inst fn get_maxOverdrawCount() -> i32;
            inst fn get_mipDebugMaterialTextureSlot() -> i32;
            inst fn get_mipDebugOpacity() -> f32;
            inst fn get_mipDebugRecentUpdateCooldown() -> f32;
            inst fn get_mipDebugStatusMode() -> crate::UnityEngine::Rendering::Universal::DebugMipMapStatusMode;
            inst fn get_mipDebugStatusShowCode() -> bool;
            inst fn get_mipDebugTerrainTexture() -> crate::UnityEngine::Rendering::Universal::DebugMipMapModeTerrainTexture;
            inst fn get_mipInfoMode() -> crate::UnityEngine::Rendering::Universal::DebugMipInfoMode;
            inst fn get_overdraw() -> bool;
            inst fn get_overdrawMode() -> crate::UnityEngine::Rendering::Universal::DebugOverdrawMode;
            inst fn get_postProcessingDebugMode() -> crate::UnityEngine::Rendering::Universal::DebugPostProcessingMode;
            inst fn get_sceneOverrideMode() -> crate::UnityEngine::Rendering::Universal::DebugSceneOverrideMode;
            inst fn get_showInfoForAllSlots() -> bool;
            inst fn get_stpDebugViewIndex() -> i32;
            inst fn get_taaDebugMode() -> crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_TaaDebugMode;
            inst fn get_validationChannels() -> crate::UnityEngine::Rendering::Universal::PixelValidationChannels;
            inst fn get_validationMode() -> crate::UnityEngine::Rendering::Universal::DebugValidationMode;
            inst fn get_validationRangeMax() -> f32;
            inst fn get_validationRangeMin() -> f32;
            inst fn get_wireframeMode() -> crate::UnityEngine::Rendering::Universal::DebugWireframeMode;
            inst fn set_enableHDR(value: bool);
            inst fn set_enableMsaa(value: bool);
            inst fn set_fullScreenDebugMode(value: crate::UnityEngine::Rendering::Universal::DebugFullScreenMode);
            inst fn set_fullScreenDebugModeOutputSizeScreenPercent(value: i32);
            inst fn set_maxOverdrawCount(value: i32);
            inst fn set_mipDebugMaterialTextureSlot(value: i32);
            inst fn set_mipDebugOpacity(value: f32);
            inst fn set_mipDebugRecentUpdateCooldown(value: f32);
            inst fn set_mipDebugStatusMode(value: crate::UnityEngine::Rendering::Universal::DebugMipMapStatusMode);
            inst fn set_mipDebugStatusShowCode(value: bool);
            inst fn set_mipDebugTerrainTexture(value: crate::UnityEngine::Rendering::Universal::DebugMipMapModeTerrainTexture);
            inst fn set_mipInfoMode(value: crate::UnityEngine::Rendering::Universal::DebugMipInfoMode);
            inst fn set_overdraw(value: bool);
            inst fn set_overdrawMode(value: crate::UnityEngine::Rendering::Universal::DebugOverdrawMode);
            inst fn set_postProcessingDebugMode(value: crate::UnityEngine::Rendering::Universal::DebugPostProcessingMode);
            inst fn set_sceneOverrideMode(value: crate::UnityEngine::Rendering::Universal::DebugSceneOverrideMode);
            inst fn set_showInfoForAllSlots(value: bool);
            inst fn set_stpDebugViewIndex(value: i32);
            inst fn set_taaDebugMode(value: crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_TaaDebugMode);
            inst fn set_validationChannels(value: crate::UnityEngine::Rendering::Universal::PixelValidationChannels);
            inst fn set_validationMode(value: crate::UnityEngine::Rendering::Universal::DebugValidationMode);
            inst fn set_validationRangeMax(value: f32);
            inst fn set_validationRangeMin(value: f32);
            inst fn set_wireframeMode(value: crate::UnityEngine::Rendering::Universal::DebugWireframeMode);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+SettingsPanel"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsRendering/SettingsPanel", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+SettingsPanel")]
    class DebugDisplaySettingsRendering_SettingsPanel: crate::UnityEngine::Rendering::DebugDisplaySettingsPanel_1<__il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>> {
        methods {
            ctor fn New(data: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>);
            inst fn _ctor(data: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+Strings"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsRendering/Strings", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+Strings")]
    class DebugDisplaySettingsRendering_Strings: __il::Il2CppObject {
        consts {
            RangeValidationSettingsContainerName: &'static str = "Pixel Range Settings";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+TaaDebugMode"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsRendering/TaaDebugMode")]
    enum DebugDisplaySettingsRendering_TaaDebugMode: i32 {
        None = 0i32,
        ShowClampedHistory = 3i32,
        ShowRawFrame = 1i32,
        ShowRawFrameNoJitter = 2i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+WidgetFactory"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DebugDisplaySettingsRendering/WidgetFactory", feature = "UnityEngine+Rendering+Universal+DebugDisplaySettingsRendering+WidgetFactory")]
    class DebugDisplaySettingsRendering_WidgetFactory: __il::Il2CppObject {
        methods {
            static fn CreateAdditionalWireframeShaderViews(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateHDR(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMSAA(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMapOverlaySize(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMapOverlays(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMaxOverdrawCount(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMipMapDebugCooldownSlider(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMipMapDebugSettings(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMipMapDebugSlotSelector(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>, hiddenCB: __il::Gc<crate::System::Func_1<bool>>, texSlotStrings: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::GUIContent>>>, texSlotValues: __il::Gc<__il::Il2CppArray<i32>>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMipMapDebugWidget(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMipMapMode(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateMipMapShowStatusCodeToggle(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateOverdrawMode(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreatePixelValidationChannels(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreatePixelValidationMode(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreatePixelValueRangeMax(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreatePixelValueRangeMin(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreatePostProcessing(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateStpDebugViews(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateTaaDebugMode(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
            static fn CreateWireframeNotSupportedWarning(panel: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering_SettingsPanel>) -> __il::Gc<crate::UnityEngine::Rendering::DebugUI_Widget>;
        }
    }
}
