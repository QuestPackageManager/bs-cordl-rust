use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ProbeDilationSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ProbeDilationSettings", feature = "UnityEngine+Rendering+ProbeDilationSettings")]
    struct ProbeDilationSettings {
        fields {
            pub enableDilation: bool,
            pub dilationDistance: f32,
            pub dilationValidityThreshold: f32,
            pub dilationIterations: i32,
            pub squaredDistWeighting: bool,
        }
        methods {
            inst fn SetDefaults();
            inst fn UpgradeFromTo(from: crate::UnityEngine::Rendering::ProbeVolumeBakingProcessSettings_SettingsVersion, to: crate::UnityEngine::Rendering::ProbeVolumeBakingProcessSettings_SettingsVersion);
        }
    }
}
