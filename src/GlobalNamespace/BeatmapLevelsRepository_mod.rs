use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelsRepository")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelsRepository", feature = "BeatmapLevelsRepository")]
    class BeatmapLevelsRepository: __il::Il2CppObject {
        fields {
            pub _beatmapLevelPacks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub _idToBeatmapLevelPack: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub _idToBeatmapLevel: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
            pub _beatmapLevelIdToBeatmapLevelPackId: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn AddBeatmapLevel(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, songPackId: __il::Gc<__il::Il2CppString>);
            inst fn GetBeatmapLevelById(levelId: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            inst fn GetBeatmapLevelPackByBeatmapLevelId(levelId: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>;
            inst fn GetBeatmapLevelPackByPackId(packId: __il::Gc<__il::Il2CppString>, ignoreCase: bool) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>;
            ctor fn New(beatmapLevelPacks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn TryGetBeatmapLevelById(levelId: __il::Gc<__il::Il2CppString>, beatmapLevel: __il::ByRefMut<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>) -> bool;
            inst fn _ctor(beatmapLevelPacks: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>) = ".ctor";
            inst fn get_beatmapLevelPacks() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>;
        }
    }
}
