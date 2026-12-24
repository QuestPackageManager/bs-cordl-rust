use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelPackDetailViewController")]
cordl_type! {
    #[il2cpp("", "LevelPackDetailViewController", feature = "LevelPackDetailViewController")]
    class LevelPackDetailViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _detailWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _packImage: __il::Gc<crate::HMUI::ImageView>,
            pub _buyButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _buyContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _loadingControl: __il::Gc<crate::GlobalNamespace::LoadingControl>,
            pub _requireInternetContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _steamMessageGameObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _kawaseBlurRenderer: __il::Gc<crate::GlobalNamespace::KawaseBlurRendererSO>,
            pub _defaultCoverSprite: __il::Gc<crate::UnityEngine::Sprite>,
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub _entitlementModel: __il::Gc<crate::GlobalNamespace::IEntitlementModel>,
            pub _dlcPromoPanelModel: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _eventBinder: __il::Gc<crate::GlobalNamespace::EventBinder>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub _blurredPackArtwork: __il::Gc<crate::UnityEngine::Sprite>,
            pub _entitlementStatus: crate::GlobalNamespace::EntitlementStatus,
        }
        consts {
            kLabelPleaseRestartGameLocalizationKey: &'static str = "LABEL_PLEASE_RESTART_GAME";
            kRefreshTimeoutTimeInSeconds: i32 = 30i32;
        }
        types {
            #[cfg(feature = "LevelPackDetailViewController+ContentType")]
            pub ContentType = crate::GlobalNamespace::LevelPackDetailViewController_ContentType;
        }
        methods {
            inst fn BuyPackButtonWasPressed();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleAdditionalContentModelDidInvalidateData();
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn OpenLevelPackProductStoreAsync();
            inst fn RefreshAvailabilityAsync();
            inst fn SetData(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>);
            inst fn ShowContent(contentType: crate::GlobalNamespace::LevelPackDetailViewController_ContentType, errorText: __il::Gc<__il::Il2CppString>);
            inst fn _DidActivate_b__22_1() = "<DidActivate>b__22_1";
            inst fn _DidActivate_b__22_2() = "<DidActivate>b__22_2";
            inst fn _DidActivate_g__HandleDidPressRefreshButton_22_0() = "<DidActivate>g__HandleDidPressRefreshButton|22_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LevelPackDetailViewController+ContentType")]
cordl_type! {
    #[il2cpp("", "LevelPackDetailViewController/ContentType")]
    enum LevelPackDetailViewController_ContentType: i32 {
        Buyable = 2i32,
        Error = 3i32,
        Loading = 0i32,
        NonBuyable = 1i32,
    }
}
