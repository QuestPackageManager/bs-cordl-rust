use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SelectLevelDestination")]
cordl_type! {
    #[il2cpp("", "SelectLevelDestination", feature = "SelectLevelDestination")]
    class SelectLevelDestination: crate::GlobalNamespace::MenuDestination {
        fields {
            pub beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic,
        }
        methods {
            ctor fn New(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic);
            inst fn _ctor(beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapCharacteristic: crate::GlobalNamespace::BeatmapCharacteristic) = ".ctor";
        }
    }
}
