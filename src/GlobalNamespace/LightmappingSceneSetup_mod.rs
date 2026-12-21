use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightmappingSceneSetup")]
cordl_type! {
    #[il2cpp("", "LightmappingSceneSetup", feature = "LightmappingSceneSetup")]
    class LightmappingSceneSetup: crate::Zenject::MonoInstaller {
        fields {
            pub _beatmapLevelSo: __il::Gc<crate::GlobalNamespace::BeatmapLevelSO>,
            pub _beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
            pub _beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub _colorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>,
            pub _standardLevelNoTransitionInstallerData: __il::Gc<crate::GlobalNamespace::StandardLevelNoTransitionInstallerData>,
        }
        methods {
            virtual(8) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_colorScheme() -> __il::Gc<crate::GlobalNamespace::ColorSchemeSO>;
            inst fn set_colorScheme(value: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>);
        }
    }
}
