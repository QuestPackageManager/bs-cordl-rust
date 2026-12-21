use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevel")]
cordl_type! {
    #[il2cpp("", "BeatmapLevel", feature = "BeatmapLevel")]
    class BeatmapLevel: __il::Il2CppObject {
        fields {
            pub version: i32,
            pub hasPrecalculatedData: bool,
            pub levelID: __il::Gc<__il::Il2CppString>,
            pub songName: __il::Gc<__il::Il2CppString>,
            pub songSubName: __il::Gc<__il::Il2CppString>,
            pub songAuthorName: __il::Gc<__il::Il2CppString>,
            pub allMappers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub allLighters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub beatsPerMinute: f32,
            pub integratedLufs: f32,
            pub songTimeOffset: f32,
            pub previewStartTime: f32,
            pub previewDuration: f32,
            pub songDuration: f32,
            pub contentRating: crate::GlobalNamespace::PlayerSensitivityFlag,
            pub previewMediaData: __il::Gc<crate::GlobalNamespace::IPreviewMediaData>,
            pub _gameplayTypeBeatmapBasicDatas: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_3<crate::GlobalNamespace::GameplayType, crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::BeatmapBasicData>>>,
            pub _characteristicsCaches: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>>>>,
            pub _beatmapKeysCache: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapKey>>,
        }
        consts {
            kInvalidVersion: i32 = -1i32;
        }
        methods {
            inst fn AddBeatmapBasicData(gameplayType: crate::GlobalNamespace::GameplayType, characteristic: crate::GlobalNamespace::BeatmapCharacteristic, difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapBasicData: __il::Gc<crate::GlobalNamespace::BeatmapBasicData>);
            inst fn CollectCharacteristics(gameplayType: crate::GlobalNamespace::GameplayType) -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>>;
            inst fn GetBeatmapKeys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::BeatmapKey>>;
            inst fn GetCharacteristics(gameplayType: crate::GlobalNamespace::GameplayType) -> __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>>;
            inst fn GetColorScheme(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn GetDifficulties(gameplayType: crate::GlobalNamespace::GameplayType, characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::BeatmapDifficulty>>;
            inst fn GetDifficultyBeatmapData_ByRef0(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> __il::Gc<crate::GlobalNamespace::BeatmapBasicData> = "GetDifficultyBeatmapData";
            inst fn GetDifficultyBeatmapData_GameplayType_BeatmapCharacteristic_BeatmapDifficulty1(gameplayType: crate::GlobalNamespace::GameplayType, characteristic: crate::GlobalNamespace::BeatmapCharacteristic, difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> __il::Gc<crate::GlobalNamespace::BeatmapBasicData> = "GetDifficultyBeatmapData";
            inst fn GetEnvironmentName_ByRef0(beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>) -> crate::GlobalNamespace::EnvironmentName = "GetEnvironmentName";
            inst fn GetEnvironmentName_GameplayType_BeatmapCharacteristic_BeatmapDifficulty1(gameplayType: crate::GlobalNamespace::GameplayType, characteristic: crate::GlobalNamespace::BeatmapCharacteristic, difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> crate::GlobalNamespace::EnvironmentName = "GetEnvironmentName";
            inst fn HasGameplayType(gameplayType: crate::GlobalNamespace::GameplayType) -> bool;
            inst fn InvalidateCaches();
            ctor fn New(version: i32, hasPrecalculatedData: bool, levelID: __il::Gc<__il::Il2CppString>, songName: __il::Gc<__il::Il2CppString>, songSubName: __il::Gc<__il::Il2CppString>, songAuthorName: __il::Gc<__il::Il2CppString>, allMappers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, allLighters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, beatsPerMinute: f32, integratedLufs: f32, songTimeOffset: f32, previewStartTime: f32, previewDuration: f32, songDuration: f32, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag, previewMediaData: __il::Gc<crate::GlobalNamespace::IPreviewMediaData>, beatmapBasicData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_3<crate::GlobalNamespace::GameplayType, crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::BeatmapBasicData>>>);
            inst fn RemoveBeatmapBasicData(gameplayType: crate::GlobalNamespace::GameplayType, characteristic: crate::GlobalNamespace::BeatmapCharacteristic, difficulty: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn _GetBeatmapKeys_b__23_3(entry: crate::System::ValueTuple_3<crate::GlobalNamespace::GameplayType, crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>) -> crate::GlobalNamespace::BeatmapKey = "<GetBeatmapKeys>b__23_3";
            inst fn _ctor(version: i32, hasPrecalculatedData: bool, levelID: __il::Gc<__il::Il2CppString>, songName: __il::Gc<__il::Il2CppString>, songSubName: __il::Gc<__il::Il2CppString>, songAuthorName: __il::Gc<__il::Il2CppString>, allMappers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, allLighters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, beatsPerMinute: f32, integratedLufs: f32, songTimeOffset: f32, previewStartTime: f32, previewDuration: f32, songDuration: f32, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag, previewMediaData: __il::Gc<crate::GlobalNamespace::IPreviewMediaData>, beatmapBasicData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_3<crate::GlobalNamespace::GameplayType, crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::BeatmapBasicData>>>) = ".ctor";
            inst fn get_gameplayTypeBeatmapBasicData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<crate::System::ValueTuple_3<crate::GlobalNamespace::GameplayType, crate::GlobalNamespace::BeatmapCharacteristic, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::BeatmapBasicData>>>;
        }
    }
}
