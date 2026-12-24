use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelPackSO")]
cordl_type! {
    #[il2cpp("", "BeatmapLevelPackSO", feature = "BeatmapLevelPackSO")]
    class BeatmapLevelPackSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _packID: __il::Gc<__il::Il2CppString>,
            pub _packName: __il::Gc<__il::Il2CppString>,
            pub _shortPackName: __il::Gc<__il::Il2CppString>,
            pub _coverImage: __il::Gc<crate::UnityEngine::Sprite>,
            pub _smallCoverImage: __il::Gc<crate::UnityEngine::Sprite>,
            pub _packBuyOption: crate::GlobalNamespace::PackBuyOption,
            pub _contentRating: crate::GlobalNamespace::PlayerSensitivityFlag,
            pub _beatmapLevelCollection: __il::Gc<crate::GlobalNamespace::BeatmapLevelCollectionSO>,
        }
        methods {
            static fn Create(packID: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPackSO>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_beatmapLevelCollection() -> __il::Gc<crate::GlobalNamespace::BeatmapLevelCollectionSO>;
            inst fn get_collectionName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_contentRating() -> crate::GlobalNamespace::PlayerSensitivityFlag;
            inst fn get_coverImage() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_packBuyOption() -> crate::GlobalNamespace::PackBuyOption;
            inst fn get_packID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_packName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_shortPackName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_smallCoverImage() -> __il::Gc<crate::UnityEngine::Sprite>;
        }
    }
}
