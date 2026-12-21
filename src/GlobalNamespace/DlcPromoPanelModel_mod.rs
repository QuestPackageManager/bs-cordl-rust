use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DlcPromoPanelModel")]
cordl_type! {
    #[il2cpp("", "DlcPromoPanelModel", feature = "DlcPromoPanelModel")]
    class DlcPromoPanelModel: __il::Il2CppObject {
        implements {
            crate::Zenject::IInitializable,
        }
        fields {
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _telemetryModel: __il::Gc<crate::Analytics::Model::TelemetryModel>,
            pub _metaRemoteAssetsManager: __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager>,
            pub _dlcPromoPanels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DlcPromoPanelDataSO>>>,
            pub _notOwnedMusicPackPromoInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>>>,
            pub _ownedMusicPackPromoInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>>>,
            pub _updatingNotOwnedPacks: bool,
            pub _initialized: bool,
            pub _random: __il::Gc<crate::System::Random>,
            pub _promoInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>>>,
            pub _priorityPromoInfos: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>>>,
            pub _initializationTask: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _cacheUpdateModelDataTask: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _loadDlcPromoPanelDataHandle: crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::GlobalNamespace::DlcPromoPanelDataSO>>>>,
            pub _loadPackPromoInfoHandles: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::AsyncOperations::AsyncOperationHandle_1<__il::Gc<crate::GlobalNamespace::PackPromoInfoSO>>>>,
            pub hotReloadDidStart: __il::Gc<crate::System::Action>,
            pub hotReloadDidFinish: __il::Gc<crate::System::Action>,
        }
        consts {
            kDefaultMaxDisplayCount: i32 = 3i32;
            kMinNumberOfNotOwnedPacks: i32 = 3i32;
        }
        types {
            #[cfg(feature = "DlcPromoPanelModel+PromoInfo")]
            pub PromoInfo = crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo;
        }
        methods {
            inst fn BuyLevelButtonWasPressed(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, page: __il::Gc<__il::Il2CppString>, customText: __il::Gc<__il::Il2CppString>);
            inst fn BuyLevelButtonWasShown(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, page: __il::Gc<__il::Il2CppString>, customText: __il::Gc<__il::Il2CppString>);
            inst fn BuyPackButtonWasPressed(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, page: __il::Gc<__il::Il2CppString>, customText: __il::Gc<__il::Il2CppString>);
            inst fn BuyPackButtonWasShown(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, page: __il::Gc<__il::Il2CppString>, customText: __il::Gc<__il::Il2CppString>);
            static fn GetExperimentEventData(itemId: __il::Gc<__il::Il2CppString>, page: __il::Gc<__il::Il2CppString>, customText: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn GetPackDataForMainMenuPromoBanner() -> __il::Gc<crate::System::Threading::Tasks::Task_1<crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>, bool>>>;
            inst fn GetPackDataForMainMenuPromoBannerInternal() -> crate::System::ValueTuple_2<__il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>, bool>;
            inst fn HandleAdditionalContentModelDidInvalidateData();
            inst fn HandleColdplayBuyClicked(itemId: __il::Gc<__il::Il2CppString>);
            inst fn HandleColdplayPurchased(itemId: __il::Gc<__il::Il2CppString>);
            inst fn HandleDidCatalogLoadOrUpdate();
            inst fn Initialize();
            inst fn InitializeAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn InitializeInternalAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn LevelPackWasPurchased(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            inst fn LevelWasPurchased(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn LoadPackPromoInfoAsync(pack: __il::Gc<crate::GlobalNamespace::PackDefinitionSO>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::GlobalNamespace::PackPromoInfoSO>>>;
            inst fn MainMenuDlcPromoBannerWasPressed(promoInfo: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>, customText: __il::Gc<__il::Il2CppString>);
            inst fn MainMenuDlcPromoBannerWasShown(promoInfo: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>, customText: __il::Gc<__il::Il2CppString>);
            ctor fn New(additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>, defaultDlcPromoPanels: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::DlcPromoPanelDataSO>>>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, telemetryModel: __il::Gc<crate::Analytics::Model::TelemetryModel>, metaRemoteAssetsManager: __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager>);
            static fn TryGetPromoGroupId(promoId: __il::Gc<__il::Il2CppString>, promoGroupId: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            inst fn UpdateDlcPromoPanelDataAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn UpdateModelDataAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn UpdateOwnedPacksAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn UpdatePromoInfosAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor(additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>, analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>, defaultDlcPromoPanels: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::DlcPromoPanelDataSO>>>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>, telemetryModel: __il::Gc<crate::Analytics::Model::TelemetryModel>, metaRemoteAssetsManager: __il::Gc<crate::BGLib::MetaRemoteAssets::MetaRemoteAssetsManager>) = ".ctor";
            inst fn add_hotReloadDidFinish(value: __il::Gc<crate::System::Action>);
            inst fn add_hotReloadDidStart(value: __il::Gc<crate::System::Action>);
            inst fn remove_hotReloadDidFinish(value: __il::Gc<crate::System::Action>);
            inst fn remove_hotReloadDidStart(value: __il::Gc<crate::System::Action>);
        }
    }
}
#[cfg(feature = "cordl_class_DlcPromoPanelModel+PromoInfo")]
cordl_type! {
    #[il2cpp("", "DlcPromoPanelModel/PromoInfo", feature = "DlcPromoPanelModel+PromoInfo")]
    class DlcPromoPanelModel_PromoInfo: __il::Il2CppObject {
        fields {
            pub promoType: crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo_PromoType,
            pub promoId: __il::Gc<__il::Il2CppString>,
            pub target: __il::Gc<__il::Il2CppString>,
            pub priority: i32,
            pub maxDisplayCount: i32,
            pub contentRating: crate::GlobalNamespace::PlayerSensitivityFlag,
            pub bannerImage: __il::Gc<crate::UnityEngine::Sprite>,
            pub bannerPromoText: __il::Gc<__il::Il2CppString>,
            pub bannerPromoTextPosition: f32,
        }
        types {
            #[cfg(feature = "DlcPromoPanelModel+PromoInfo+PromoType")]
            pub PromoType = crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo_PromoType;
        }
        methods {
            ctor fn New_DlcPromoPanelModel_PromoInfo_PromoType_Il2CppString_Il2CppString_PromoBannerInfoSO_PlayerSensitivityFlag_i32_i32_0(promoType: crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo_PromoType, promoId: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, promoBannerInfo: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag, maxDisplayCount: i32, priority: i32);
            ctor fn New_Il2CppString_i32_i32_DlcPromoPanelModel_PromoInfo2(promoId: __il::Gc<__il::Il2CppString>, priority: i32, maxDisplayCount: i32, sourcePromoInfo: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>);
            ctor fn New_PackPromoInfoSO_LevelPromoInfo_PlayerSensitivityFlag1(levelPromoInfo: __il::Gc<crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo>, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag);
            inst fn _ctor_DlcPromoPanelModel_PromoInfo_PromoType_Il2CppString_Il2CppString_PromoBannerInfoSO_PlayerSensitivityFlag_i32_i32_0(promoType: crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo_PromoType, promoId: __il::Gc<__il::Il2CppString>, target: __il::Gc<__il::Il2CppString>, promoBannerInfo: __il::Gc<crate::GlobalNamespace::PromoBannerInfoSO>, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag, maxDisplayCount: i32, priority: i32) = ".ctor";
            inst fn _ctor_Il2CppString_i32_i32_DlcPromoPanelModel_PromoInfo2(promoId: __il::Gc<__il::Il2CppString>, priority: i32, maxDisplayCount: i32, sourcePromoInfo: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel_PromoInfo>) = ".ctor";
            inst fn _ctor_PackPromoInfoSO_LevelPromoInfo_PlayerSensitivityFlag1(levelPromoInfo: __il::Gc<crate::GlobalNamespace::PackPromoInfoSO_LevelPromoInfo>, contentRating: crate::GlobalNamespace::PlayerSensitivityFlag) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_DlcPromoPanelModel+PromoInfo+PromoType")]
cordl_type! {
    #[il2cpp("", "DlcPromoPanelModel/PromoInfo/PromoType")]
    enum DlcPromoPanelModel_PromoInfo_PromoType: i32 {
        Level = 1i32,
        Pack = 0i32,
        Store = 2i32,
    }
}
