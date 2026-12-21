use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelChecksums")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelChecksums", feature = "BeatmapLevelChecksums")]
    struct BeatmapLevelChecksums {
        fields {
            pub beatmapLevelChecksum: __il::Gc<__il::Il2CppString>,
            pub coverImageChecksum: __il::Gc<__il::Il2CppString>,
            pub songAudioClipChecksum: __il::Gc<__il::Il2CppString>,
            pub audioDataAssetChecksum: __il::Gc<__il::Il2CppString>,
            pub difficultyBeatmapsChecksums: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BeatmapLevelChecksums_DifficultyBeatmapChecksums>>,
        }
        types {
            #[cfg(feature = "BeatmapLevelChecksums+DifficultyBeatmapChecksums")]
            pub DifficultyBeatmapChecksums = crate::GlobalNamespace::BeatmapLevelChecksums_DifficultyBeatmapChecksums;
        }
        methods {
            inst fn GetOrAddDifficultyBeatmapChecksums(beatmapDifficulty: __il::Gc<__il::Il2CppString>, beatmapCharacteristic: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::BeatmapLevelChecksums_DifficultyBeatmapChecksums;
            inst fn SetDifficultyBeatmapChecksums(beatmapDifficulty: __il::Gc<__il::Il2CppString>, beatmapCharacteristic: __il::Gc<__il::Il2CppString>, beatmapAssetChecksum: __il::Gc<__il::Il2CppString>, lightshowAssetChecksum: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(other: crate::GlobalNamespace::BeatmapLevelChecksums) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapLevelChecksums+DifficultyBeatmapChecksums")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelChecksums/DifficultyBeatmapChecksums", feature = "BeatmapLevelChecksums+DifficultyBeatmapChecksums")]
    struct BeatmapLevelChecksums_DifficultyBeatmapChecksums {
        fields {
            pub beatmapDifficulty: __il::Gc<__il::Il2CppString>,
            pub beatmapCharacteristic: __il::Gc<__il::Il2CppString>,
            pub beatmapAssetChecksum: __il::Gc<__il::Il2CppString>,
            pub lightshowAssetChecksum: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn _ctor_BeatmapLevelChecksums_DifficultyBeatmapChecksums1(other: crate::GlobalNamespace::BeatmapLevelChecksums_DifficultyBeatmapChecksums) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_Il2CppString_Il2CppString0(beatmapDifficulty: __il::Gc<__il::Il2CppString>, beatmapCharacteristic: __il::Gc<__il::Il2CppString>, beatmapAssetChecksum: __il::Gc<__il::Il2CppString>, lightshowAssetChecksum: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
