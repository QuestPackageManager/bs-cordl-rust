use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PackDefinitionSO")]
cordl_type! {
    #[il2cpp("", "PackDefinitionSO", feature = "PackDefinitionSO")]
    class PackDefinitionSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _beatmapLevelPack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPackSO>,
            pub _allowUnsortedLevels: bool,
            pub _order: i32,
            pub _leaderboardIds: __il::Gc<crate::GlobalNamespace::PackDefinitionSO_LeaderboardIds>,
            pub _levelProductPacks: __il::Gc<crate::GlobalNamespace::PackDefinitionSO_LevelProductPacks>,
            pub _tags: crate::GlobalNamespace::PackDefinitionSO_Tags,
            pub _packPromoInfoReference: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::PackPromoInfoSO>>>,
            pub _perceivedLoudnessPerLevel: __il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO>,
            pub _credits: __il::Gc<crate::GlobalNamespace::PackDefinitionSO_Credits>,
        }
        types {
            #[cfg(feature = "PackDefinitionSO+Credits")]
            pub Credits = crate::GlobalNamespace::PackDefinitionSO_Credits;
            #[cfg(feature = "PackDefinitionSO+LeaderboardIds")]
            pub LeaderboardIds = crate::GlobalNamespace::PackDefinitionSO_LeaderboardIds;
            #[cfg(feature = "PackDefinitionSO+LevelProductPacks")]
            pub LevelProductPacks = crate::GlobalNamespace::PackDefinitionSO_LevelProductPacks;
            #[cfg(feature = "PackDefinitionSO+Tags")]
            pub Tags = crate::GlobalNamespace::PackDefinitionSO_Tags;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_allowUnsortedLevels() -> bool;
            inst fn get_content() -> __il::Gc<crate::GlobalNamespace::BeatmapLevelPackSO>;
            inst fn get_credits() -> __il::Gc<crate::GlobalNamespace::PackDefinitionSO_Credits>;
            inst fn get_discontinuedLevelIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_hasCredits() -> bool;
            inst fn get_isBuiltIn() -> bool;
            inst fn get_isBuiltInContent() -> bool;
            inst fn get_isCampaignOnly() -> bool;
            inst fn get_isDLC() -> bool;
            inst fn get_isDiscontinued() -> bool;
            inst fn get_isEntitlementCheckSkipped() -> bool;
            inst fn get_isExportedToBackend() -> bool;
            inst fn get_isHidden() -> bool;
            inst fn get_isInDevelopment() -> bool;
            inst fn get_isIndividualSongs() -> bool;
            inst fn get_isOST() -> bool;
            inst fn get_leaderboardIds() -> __il::Gc<crate::GlobalNamespace::PackDefinitionSO_LeaderboardIds>;
            inst fn get_levelPackProductData() -> __il::Gc<crate::GlobalNamespace::ILevelPackProductData_1<__il::Gc<crate::GlobalNamespace::ILevelProductData>>>;
            inst fn get_levelProductPacks() -> __il::Gc<crate::GlobalNamespace::PackDefinitionSO_LevelProductPacks>;
            inst fn get_order() -> i32;
            inst fn get_packPromoInfoReference() -> __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::PackPromoInfoSO>>>;
            inst fn get_perceivedLoudness() -> __il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO>;
            inst fn get_tags() -> crate::GlobalNamespace::PackDefinitionSO_Tags;
            inst fn set_allowUnsortedLevels(value: bool);
            inst fn set_content(value: __il::Gc<crate::GlobalNamespace::BeatmapLevelPackSO>);
            inst fn set_levelProductPacks(value: __il::Gc<crate::GlobalNamespace::PackDefinitionSO_LevelProductPacks>);
            inst fn set_order(value: i32);
            inst fn set_packPromoInfoReference(value: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::PackPromoInfoSO>>>);
            inst fn set_perceivedLoudness(value: __il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO>);
            inst fn set_tags(value: crate::GlobalNamespace::PackDefinitionSO_Tags);
        }
    }
}
#[cfg(feature = "cordl_class_PackDefinitionSO+Credits")]
cordl_type! {
    #[il2cpp("", "PackDefinitionSO/Credits", feature = "PackDefinitionSO+Credits")]
    class PackDefinitionSO_Credits: __il::Il2CppObject {
        fields {
            pub order: i32,
            pub creditsPrefab: __il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceGameObject>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PackDefinitionSO+LeaderboardIds")]
cordl_type! {
    #[il2cpp("", "PackDefinitionSO/LeaderboardIds", feature = "PackDefinitionSO+LeaderboardIds")]
    class PackDefinitionSO_LeaderboardIds: __il::Il2CppObject {
        fields {
            pub _riftLeaderboardIds: __il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>,
            pub _questLeaderboardIds: __il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>,
            pub _steamLeaderboardIds: __il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_questLeaderboardIds() -> __il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>;
            inst fn get_riftLeaderboardIds() -> __il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>;
            inst fn get_steamLeaderboardIds() -> __il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>;
            inst fn set_questLeaderboardIds(value: __il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>);
            inst fn set_riftLeaderboardIds(value: __il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>);
            inst fn set_steamLeaderboardIds(value: __il::Gc<crate::GlobalNamespace::LeaderboardIdsSO>);
        }
    }
}
#[cfg(feature = "cordl_class_PackDefinitionSO+LevelProductPacks")]
cordl_type! {
    #[il2cpp("", "PackDefinitionSO/LevelProductPacks", feature = "PackDefinitionSO+LevelProductPacks")]
    class PackDefinitionSO_LevelProductPacks: __il::Il2CppObject {
        fields {
            pub _steamLevelProductPacks: __il::Gc<crate::GlobalNamespace::SteamLevelProductPacksSO>,
            pub _oculusLevelProductPacks: __il::Gc<crate::GlobalNamespace::OculusLevelProductPacksSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_oculusLevelProductPacks() -> __il::Gc<crate::GlobalNamespace::OculusLevelProductPacksSO>;
            inst fn get_steamLevelProductPacks() -> __il::Gc<crate::GlobalNamespace::SteamLevelProductPacksSO>;
            inst fn set_oculusLevelProductPacks(value: __il::Gc<crate::GlobalNamespace::OculusLevelProductPacksSO>);
            inst fn set_steamLevelProductPacks(value: __il::Gc<crate::GlobalNamespace::SteamLevelProductPacksSO>);
        }
    }
}
#[cfg(feature = "cordl_class_PackDefinitionSO+Tags")]
cordl_type! {
    #[il2cpp("", "PackDefinitionSO/Tags")]
    enum PackDefinitionSO_Tags: i32 {
        BuiltIn = 1i32,
        CampaignOnly = 8i32,
        DLC = 2i32,
        Hidden = 0i32,
        InDevelopment = 4i32,
    }
}
