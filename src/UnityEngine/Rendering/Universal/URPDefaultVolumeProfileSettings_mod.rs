use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+URPDefaultVolumeProfileSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "URPDefaultVolumeProfileSettings", feature = "UnityEngine+Rendering+Universal+URPDefaultVolumeProfileSettings")]
    class URPDefaultVolumeProfileSettings: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IDefaultVolumeProfileSettings,
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub m_Version: crate::UnityEngine::Rendering::Universal::URPDefaultVolumeProfileSettings_Version,
            pub m_VolumeProfile: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+URPDefaultVolumeProfileSettings+Version")]
            pub Version = crate::UnityEngine::Rendering::Universal::URPDefaultVolumeProfileSettings_Version;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_version() -> i32;
            inst fn get_volumeProfile() -> __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>;
            inst fn set_volumeProfile(value: __il::Gc<crate::UnityEngine::Rendering::VolumeProfile>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+URPDefaultVolumeProfileSettings+Version"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "URPDefaultVolumeProfileSettings/Version")]
    enum URPDefaultVolumeProfileSettings_Version: i32 {
        Initial = 0i32,
    }
}
