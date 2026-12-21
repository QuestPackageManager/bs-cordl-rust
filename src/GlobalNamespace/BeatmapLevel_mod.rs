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
            pub _beatmapBasicDatas: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::BeatmapBasicData>>>,
            pub _characteristicsCache: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
            pub _beatmapKeysCache: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapKey>>,
        }
        consts {
            kInvalidVersion: i32 = -1i32;
        }
        methods {
            inst fn AddBeatmapBasicData(characteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, difficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapBasicData: __il::Gc<crate::GlobalNamespace::BeatmapBasicData>);
            inst fn GetBeatmapKeys() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::BeatmapKey>>;
            inst fn GetCharacteristics() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>;
            inst fn GetColorScheme(characteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> __il::Gc<crate::GlobalNamespace::ColorScheme>;
            inst fn GetDifficulties(characteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::GlobalNamespace::BeatmapDifficulty>>;
            inst fn GetDifficultyBeatmapData(characteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> __il::Gc<crate::GlobalNamespace::BeatmapBasicData>;
            inst fn GetEnvironmentName(characteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, difficulty: crate::GlobalNamespace::BeatmapDifficulty) -> crate::GlobalNamespace::EnvironmentName;
            ctor fn New(version: i32, hasPrecalculatedData: bool, levelID: __il::Gc<__il::Il2CppString>, songName: __il::Gc<__il::Il2CppString>, songSubName: __il::Gc<__il::Il2CppString>, songAuthorName: __il::Gc<__il::Il2CppString>, allMappers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, allLighters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, beatsPerMinute: f32, integratedLufs: f32, songTimeOffset: f32, previewStartTime: f32, previewDuration: f32, songDuration: f32, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag, previewMediaData: __il::Gc<crate::GlobalNamespace::IPreviewMediaData>, beatmapBasicData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::BeatmapBasicData>>>);
            inst fn RemoveBeatmapBasicData(characteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, difficulty: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn _GetBeatmapKeys_b__25_0(entry: crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, crate::GlobalNamespace::BeatmapDifficulty>) -> crate::GlobalNamespace::BeatmapKey = "<GetBeatmapKeys>b__25_0";
            inst fn _ctor(version: i32, hasPrecalculatedData: bool, levelID: __il::Gc<__il::Il2CppString>, songName: __il::Gc<__il::Il2CppString>, songSubName: __il::Gc<__il::Il2CppString>, songAuthorName: __il::Gc<__il::Il2CppString>, allMappers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, allLighters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, beatsPerMinute: f32, integratedLufs: f32, songTimeOffset: f32, previewStartTime: f32, previewDuration: f32, songDuration: f32, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag, previewMediaData: __il::Gc<crate::GlobalNamespace::IPreviewMediaData>, beatmapBasicData: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::BeatmapBasicData>>>) = ".ctor";
            inst fn get_beatmapBasicData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyDictionary_2<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, crate::GlobalNamespace::BeatmapDifficulty>, __il::Gc<crate::GlobalNamespace::BeatmapBasicData>>>;
        }
    }
}
