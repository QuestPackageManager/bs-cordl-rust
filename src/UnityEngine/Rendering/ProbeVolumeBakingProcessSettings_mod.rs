use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingProcessSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingProcessSettings", feature = "UnityEngine+Rendering+ProbeVolumeBakingProcessSettings")]
    struct ProbeVolumeBakingProcessSettings {
        fields {
            pub m_Version: crate::UnityEngine::Rendering::ProbeVolumeBakingProcessSettings_SettingsVersion,
            pub dilationSettings: crate::UnityEngine::Rendering::ProbeDilationSettings,
            pub virtualOffsetSettings: crate::UnityEngine::Rendering::VirtualOffsetSettings,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ProbeVolumeBakingProcessSettings+SettingsVersion")]
            pub SettingsVersion = crate::UnityEngine::Rendering::ProbeVolumeBakingProcessSettings_SettingsVersion;
        }
        methods {
            inst fn SetDefaults();
            inst fn Upgrade();
            inst fn _ctor(dilationSettings: crate::UnityEngine::Rendering::ProbeDilationSettings, virtualOffsetSettings: crate::UnityEngine::Rendering::VirtualOffsetSettings) = ".ctor";
            static fn get_Default() -> crate::UnityEngine::Rendering::ProbeVolumeBakingProcessSettings;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+ProbeVolumeBakingProcessSettings+SettingsVersion"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeVolumeBakingProcessSettings/SettingsVersion")]
    enum ProbeVolumeBakingProcessSettings_SettingsVersion: i32 {
        Initial = 0i32,
        Current = 1i32,
        Max = 2i32,
        ;
        ThreadedVirtualOffset = Current,
    }
}
