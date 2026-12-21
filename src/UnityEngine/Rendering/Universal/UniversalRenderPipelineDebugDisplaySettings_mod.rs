use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRenderPipelineDebugDisplaySettings"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRenderPipelineDebugDisplaySettings", feature = "UnityEngine+Rendering+Universal+UniversalRenderPipelineDebugDisplaySettings")]
    class UniversalRenderPipelineDebugDisplaySettings: crate::UnityEngine::Rendering::DebugDisplaySettings_1<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalRenderPipelineDebugDisplaySettings>> {
        fields {
            pub _commonSettings_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsCommon>,
            pub _materialSettings_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial>,
            pub _renderingSettings_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>,
            pub _lightingSettings_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting>,
            pub _volumeSettings_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>,
            pub _displayStats_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsStats_1<crate::UnityEngine::Rendering::Universal::URPProfileId>>,
            pub _gpuResidentDrawerSettings_k__BackingField: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>,
        }
        methods {
            ctor fn New();
            virtual(10) fn Reset();
            inst fn UpdateDisplayStats();
            inst fn UpdateMaterials();
            inst fn _ctor() = ".ctor";
            virtual(8) fn get_IsPostProcessingAllowed() -> bool;
            inst fn get_commonSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsCommon>;
            inst fn get_displayStats() -> __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsStats_1<crate::UnityEngine::Rendering::Universal::URPProfileId>>;
            inst fn get_gpuResidentDrawerSettings() -> __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>;
            inst fn get_lightingSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting>;
            inst fn get_materialSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial>;
            inst fn get_renderingSettings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>;
            inst fn get_volumeSettings() -> __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>;
            inst fn set_commonSettings(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsCommon>);
            inst fn set_displayStats(value: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsStats_1<crate::UnityEngine::Rendering::Universal::URPProfileId>>);
            inst fn set_gpuResidentDrawerSettings(value: __il::Gc<crate::UnityEngine::Rendering::DebugDisplayGPUResidentDrawer>);
            inst fn set_lightingSettings(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsLighting>);
            inst fn set_materialSettings(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsMaterial>);
            inst fn set_renderingSettings(value: __il::Gc<crate::UnityEngine::Rendering::Universal::DebugDisplaySettingsRendering>);
            inst fn set_volumeSettings(value: __il::Gc<crate::UnityEngine::Rendering::DebugDisplaySettingsVolume>);
        }
    }
}
