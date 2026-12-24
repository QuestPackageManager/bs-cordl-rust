use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IDefaultVolumeProfileAsset")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IDefaultVolumeProfileAsset", feature = "UnityEngine+Rendering+IDefaultVolumeProfileAsset")]
    interface IDefaultVolumeProfileAsset, contract = IDefaultVolumeProfileAsset_Methods {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        methods {
            virtual(0) fn get_defaultVolumeProfile() -> __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>;
            virtual(1) fn set_defaultVolumeProfile(value: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
        }
    }
}
