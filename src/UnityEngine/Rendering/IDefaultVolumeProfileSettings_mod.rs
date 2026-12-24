use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDefaultVolumeProfileSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IDefaultVolumeProfileSettings", feature = "UnityEngine+Rendering+IDefaultVolumeProfileSettings")]
    interface IDefaultVolumeProfileSettings, contract = IDefaultVolumeProfileSettings_Methods {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        methods {
            virtual(0) fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            virtual(1) fn get_volumeProfile() -> __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>;
            virtual(2) fn set_volumeProfile(value: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
        }
    }
}
