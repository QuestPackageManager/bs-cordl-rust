use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentSceneSetupData")]
cordl_type! {
    #[il2cpp("", "EnvironmentSceneSetupData", feature = "EnvironmentSceneSetupData")]
    class EnvironmentSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub hideBranding: bool,
            pub environmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
        }
        methods {
            ctor fn New(environmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, hideBranding: bool);
            inst fn _ctor(environmentInfo: __il::Gc<crate::GlobalNamespace::EnvironmentInfoSO>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, hideBranding: bool) = ".ctor";
        }
    }
}
