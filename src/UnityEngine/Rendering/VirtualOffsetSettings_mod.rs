use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+VirtualOffsetSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "VirtualOffsetSettings", feature = "UnityEngine+Rendering+VirtualOffsetSettings")]
    struct VirtualOffsetSettings {
        fields {
            pub useVirtualOffset: bool,
            pub validityThreshold: f32,
            pub outOfGeoOffset: f32,
            pub searchMultiplier: f32,
            pub rayOriginBias: f32,
            pub collisionMask: crate::UnityEngine::LayerMask,
        }
        methods {
            inst fn SetDefaults();
            inst fn UpgradeFromTo(from: crate::UnityEngine::Rendering::ProbeVolumeBakingProcessSettings_SettingsVersion, to: crate::UnityEngine::Rendering::ProbeVolumeBakingProcessSettings_SettingsVersion);
        }
    }
}
