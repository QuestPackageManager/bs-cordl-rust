use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelPack")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelPack", feature = "BeatmapLevelPack")]
    class BeatmapLevelPack: __il::Il2CppObject {
        fields {
            pub packID: __il::Gc<__il::Il2CppString>,
            pub packName: __il::Gc<__il::Il2CppString>,
            pub shortPackName: __il::Gc<__il::Il2CppString>,
            pub coverImage: __il::Gc<crate::UnityEngine::Sprite>,
            pub smallCoverImage: __il::Gc<crate::UnityEngine::Sprite>,
            pub packBuyOption: crate::GlobalNamespace::PackBuyOption,
            pub contentRating: crate::GlobalNamespace::PlayerSensitivityFlag,
            pub isDiscontinued: bool,
            pub _beatmapLevels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
            pub _additionalBeatmapLevels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
            pub _allBeatmapLevels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
        }
        consts {
            kFilteredLevelPackId: &'static str = "filtered_pack_id";
        }
        methods {
            inst fn AddAdditionalBeatmapLevel(levelToAdd: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn AllBeatmapLevels() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>;
            inst fn ClearAdditionalBeatmapLevels();
            static fn CreateLevelPackForFiltering(beatmapLevels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>;
            ctor fn New(packID: __il::Gc<__il::Il2CppString>, packName: __il::Gc<__il::Il2CppString>, shortPackName: __il::Gc<__il::Il2CppString>, coverImage: __il::Gc<crate::UnityEngine::Sprite>, smallCoverImage: __il::Gc<crate::UnityEngine::Sprite>, packBuyOption: crate::GlobalNamespace::PackBuyOption, beatmapLevels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag, isDiscontinued: bool);
            inst fn SetAdditionalBeatmapLevels(additionalBeatmapLevels: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
            inst fn _ctor(packID: __il::Gc<__il::Il2CppString>, packName: __il::Gc<__il::Il2CppString>, shortPackName: __il::Gc<__il::Il2CppString>, coverImage: __il::Gc<crate::UnityEngine::Sprite>, smallCoverImage: __il::Gc<crate::UnityEngine::Sprite>, packBuyOption: crate::GlobalNamespace::PackBuyOption, beatmapLevels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag, isDiscontinued: bool) = ".ctor";
            inst fn get_additionalBeatmapLevels() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapLevel>>>;
            inst fn get_canBuyPack() -> bool;
        }
    }
}
