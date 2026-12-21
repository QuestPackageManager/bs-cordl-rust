use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectLevelDestination")]
cordl_type! {
    #[il2cpp("", "SelectLevelDestination", feature = "SelectLevelDestination")]
    class SelectLevelDestination: crate::GlobalNamespace::MenuDestination {
        fields {
            pub beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>,
        }
        methods {
            ctor fn New(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>);
            inst fn _ctor(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>) = ".ctor";
        }
    }
}
