use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentSceneSetupData")]
cordl_type! {
    #[il2cpp("", "EnvironmentSceneSetupData", feature = "EnvironmentSceneSetupData")]
    class EnvironmentSceneSetupData: crate::GlobalNamespace::SceneSetupData {
        fields {
            pub hideBranding: bool,
            pub environmentSerializedName: __il::Gc<__il::Il2CppString>,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
        }
        methods {
            ctor fn New(environmentSerializedName: __il::Gc<__il::Il2CppString>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, hideBranding: bool);
            inst fn _ctor(environmentSerializedName: __il::Gc<__il::Il2CppString>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, hideBranding: bool) = ".ctor";
        }
    }
}
