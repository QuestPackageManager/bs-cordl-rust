use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelDetailViewController")]
cordl_type! {
    #[il2cpp("", "StandardLevelDetailViewController", feature = "StandardLevelDetailViewController")]
    class StandardLevelDetailViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _standardLevelDetailView: __il::Gc<crate::GlobalNamespace::StandardLevelDetailView>,
            pub _standardLevelBuyView: __il::Gc<crate::GlobalNamespace::StandardLevelBuyView>,
            pub _standardLevelBuyInfoView: __il::Gc<crate::GlobalNamespace::StandardLevelBuyInfoView>,
            pub _loadingControl: __il::Gc<crate::GlobalNamespace::LoadingControl>,
            pub _noAllowedBeatmapInfoContainer: __il::Gc<crate::UnityEngine::GameObject>,
            pub _playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>,
            pub _additionalContentModel: __il::Gc<crate::GlobalNamespace::IAdditionalContentModel>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _dlcPromoPanelModel: __il::Gc<crate::GlobalNamespace::DlcPromoPanelModel>,
            pub _analyticsModel: __il::Gc<crate::GlobalNamespace::IAnalyticsModel>,
            pub _beatmapCharacteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>,
            pub didPressActionButtonEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>>>,
            pub didPressOpenLevelPackButtonEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>,
            pub levelFavoriteStatusDidChangeEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, bool>>,
            pub didPressPracticeButtonEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>,
            pub didChangeDifficultyBeatmapEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>>>,
            pub didChangeContentEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, crate::GlobalNamespace::StandardLevelDetailViewController_ContentType>>,
            pub _ownedObjectsEventBinder: __il::Gc<crate::GlobalNamespace::EventBinder>,
            pub _eventBinder: __il::Gc<crate::GlobalNamespace::EventBinder>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>,
            pub _canBuyPack: bool,
            pub _allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub _notAllowedCharacteristics: __il::Gc<crate::System::Collections::Generic::HashSet_1<crate::GlobalNamespace::BeatmapCharacteristic>>,
            pub _contentIsOwnedAndReady: bool,
            pub _entitlementStatus: crate::GlobalNamespace::EntitlementStatus,
        }
        consts {
            kLabelPleaseRestartGameLocalizationKey: &'static str = "LABEL_PLEASE_RESTART_GAME";
            kLoadingDataErrorNoInternetLocalizationKey: &'static str = "ERROR_LOADING_DATA_NO_INTERNET_MESSAGE";
            kRefreshTimeoutTimeInSeconds: i32 = 30i32;
        }
        types {
            #[cfg(feature = "StandardLevelDetailViewController+ContentType")]
            pub ContentType = crate::GlobalNamespace::StandardLevelDetailViewController_ContentType;
            #[cfg(feature = "StandardLevelDetailViewController+__BuyPackButtonWasPressed_b__57_0_d")]
            pub __BuyPackButtonWasPressed_b__57_0_d = crate::GlobalNamespace::StandardLevelDetailViewController___BuyPackButtonWasPressed_b__57_0_d;
            #[cfg(feature = "StandardLevelDetailViewController+__OpenLevelProductStoreOrShowBuyInfo_b__58_0_d")]
            pub __OpenLevelProductStoreOrShowBuyInfo_b__58_0_d = crate::GlobalNamespace::StandardLevelDetailViewController___OpenLevelProductStoreOrShowBuyInfo_b__58_0_d;
            #[cfg(feature = "StandardLevelDetailViewController+__OpenLevelProductStore_b__59_0_d")]
            pub __OpenLevelProductStore_b__59_0_d = crate::GlobalNamespace::StandardLevelDetailViewController___OpenLevelProductStore_b__59_0_d;
            #[cfg(feature = "StandardLevelDetailViewController+__RefreshAvailabilityIfNeeded_b__60_0_d")]
            pub __RefreshAvailabilityIfNeeded_b__60_0_d = crate::GlobalNamespace::StandardLevelDetailViewController___RefreshAvailabilityIfNeeded_b__60_0_d;
        }
        methods {
            inst fn BuyLevelButtonWasPressed();
            inst fn BuyPackButtonWasPressed();
            inst fn ClearSelected();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleDidChangeDifficultyBeatmap(view: __il::Gc<crate::GlobalNamespace::StandardLevelDetailView>);
            inst fn HandleDidFavoriteToggleChange(toggle: __il::Gc<crate::UnityEngine::UI::Toggle>);
            ctor fn New();
            virtual(4) fn OnDestroy();
            inst fn OpenLevelProductStore();
            inst fn OpenLevelProductStoreOrShowBuyInfo();
            inst fn RefreshAvailabilityIfNeeded();
            inst fn RefreshContentLevelDetailView();
            inst fn SetData_BeatmapLevelPack_BeatmapLevel__cordl_bool__cordl_bool_Il2CppString_BeatmapDifficultyMask_Il2CppArray1(pack: __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, hidePracticeButton: bool, canBuyPack: bool, playButtonText: __il::Gc<__il::Il2CppString>, allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask, notAllowedCharacteristics: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>>) = "SetData";
            inst fn SetData_BeatmapLevel__cordl_bool_Il2CppString_BeatmapDifficultyMask_Il2CppArray0(beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, hidePracticeButton: bool, playButtonText: __il::Gc<__il::Il2CppString>, allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask, notAllowedCharacteristics: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::BeatmapCharacteristic>>) = "SetData";
            inst fn ShowContent(contentType: crate::GlobalNamespace::StandardLevelDetailViewController_ContentType, errorText: __il::Gc<__il::Il2CppString>);
            inst fn ShowLoadingAndDoSomething(action: __il::Gc<crate::System::Func_2<crate::System::Threading::CancellationToken, __il::Gc<crate::System::Threading::Tasks::Task>>>, timeoutInSeconds: i32);
            inst fn ShowOwnedContent();
            inst fn _BuyPackButtonWasPressed_b__57_0(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<BuyPackButtonWasPressed>b__57_0";
            inst fn _DidActivate_b__49_0() = "<DidActivate>b__49_0";
            inst fn _DidActivate_b__49_1() = "<DidActivate>b__49_1";
            inst fn _DidActivate_b__49_2() = "<DidActivate>b__49_2";
            inst fn _DidActivate_b__49_3() = "<DidActivate>b__49_3";
            inst fn _DidActivate_b__49_4() = "<DidActivate>b__49_4";
            inst fn _DidActivate_b__49_5() = "<DidActivate>b__49_5";
            inst fn _DidActivate_b__49_6() = "<DidActivate>b__49_6";
            inst fn _OpenLevelProductStoreOrShowBuyInfo_b__58_0(_cordl__: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<OpenLevelProductStoreOrShowBuyInfo>b__58_0";
            inst fn _OpenLevelProductStore_b__59_0(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<OpenLevelProductStore>b__59_0";
            inst fn _RefreshAvailabilityIfNeeded_b__60_0(token: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task> = "<RefreshAvailabilityIfNeeded>b__60_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeContentEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, crate::GlobalNamespace::StandardLevelDetailViewController_ContentType>>);
            inst fn add_didChangeDifficultyBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>>>);
            inst fn add_didPressActionButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>>>);
            inst fn add_didPressOpenLevelPackButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn add_didPressPracticeButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
            inst fn add_levelFavoriteStatusDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, bool>>);
            inst fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_beatmapLevel() -> __il::Gc<crate::GlobalNamespace::BeatmapLevel>;
            inst fn remove_didChangeContentEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, crate::GlobalNamespace::StandardLevelDetailViewController_ContentType>>);
            inst fn remove_didChangeDifficultyBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>>>);
            inst fn remove_didPressActionButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>>>);
            inst fn remove_didPressOpenLevelPackButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, __il::Gc<crate::GlobalNamespace::BeatmapLevelPack>>>);
            inst fn remove_didPressPracticeButtonEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, __il::Gc<crate::GlobalNamespace::BeatmapLevel>>>);
            inst fn remove_levelFavoriteStatusDidChangeEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>, bool>>);
        }
    }
}
#[cfg(feature = "cordl_class_StandardLevelDetailViewController+ContentType")]
cordl_type! {
    #[il2cpp("", "StandardLevelDetailViewController/ContentType")]
    enum StandardLevelDetailViewController_ContentType: i32 {
        Buy = 4i32,
        BuyInfo = 5i32,
        Error = 6i32,
        Inactive = 7i32,
        Loading = 0i32,
        NoAllowedDifficultyBeatmap = 2i32,
        OwnedAndDownloading = 3i32,
        OwnedAndReady = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_StandardLevelDetailViewController+__BuyPackButtonWasPressed_b__57_0_d"
)]
cordl_type! {
    #[il2cpp("", "StandardLevelDetailViewController/<<BuyPackButtonWasPressed>b__57_0>d", feature = "StandardLevelDetailViewController+__BuyPackButtonWasPressed_b__57_0_d")]
    struct StandardLevelDetailViewController___BuyPackButtonWasPressed_b__57_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub __4__this: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>,
            pub token: crate::System::Threading::CancellationToken,
            pub __u__1: crate::System::Runtime::CompilerServices::TaskAwaiter_1<crate::GlobalNamespace::OpenProductStoreResult>,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
#[cfg(
    feature = "cordl_class_StandardLevelDetailViewController+__OpenLevelProductStoreOrShowBuyInfo_b__58_0_d"
)]
cordl_type! {
    #[il2cpp("", "StandardLevelDetailViewController/<<OpenLevelProductStoreOrShowBuyInfo>b__58_0>d", feature = "StandardLevelDetailViewController+__OpenLevelProductStoreOrShowBuyInfo_b__58_0_d")]
    struct StandardLevelDetailViewController___OpenLevelProductStoreOrShowBuyInfo_b__58_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub __4__this: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>,
            pub __u__1: crate::System::Runtime::CompilerServices::TaskAwaiter_1<crate::GlobalNamespace::IsPackBetterBuyThanLevelResult>,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
#[cfg(feature = "cordl_class_StandardLevelDetailViewController+__OpenLevelProductStore_b__59_0_d")]
cordl_type! {
    #[il2cpp("", "StandardLevelDetailViewController/<<OpenLevelProductStore>b__59_0>d", feature = "StandardLevelDetailViewController+__OpenLevelProductStore_b__59_0_d")]
    struct StandardLevelDetailViewController___OpenLevelProductStore_b__59_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub __4__this: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>,
            pub token: crate::System::Threading::CancellationToken,
            pub __u__1: crate::System::Runtime::CompilerServices::TaskAwaiter_1<crate::GlobalNamespace::OpenProductStoreResult>,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
#[cfg(
    feature = "cordl_class_StandardLevelDetailViewController+__RefreshAvailabilityIfNeeded_b__60_0_d"
)]
cordl_type! {
    #[il2cpp("", "StandardLevelDetailViewController/<<RefreshAvailabilityIfNeeded>b__60_0>d", feature = "StandardLevelDetailViewController+__RefreshAvailabilityIfNeeded_b__60_0_d")]
    struct StandardLevelDetailViewController___RefreshAvailabilityIfNeeded_b__60_0_d {
        implements {
            crate::System::Runtime::CompilerServices::IAsyncStateMachine,
        }
        fields {
            pub __1__state: i32,
            pub __t__builder: crate::System::Runtime::CompilerServices::AsyncTaskMethodBuilder,
            pub __4__this: __il::Gc<crate::GlobalNamespace::StandardLevelDetailViewController>,
            pub token: crate::System::Threading::CancellationToken,
            pub __u__1: crate::System::Runtime::CompilerServices::TaskAwaiter_1<crate::GlobalNamespace::EntitlementStatus>,
        }
        methods {
            inst fn MoveNext();
            inst fn SetStateMachine(stateMachine: __il::Gc<crate::System::Runtime::CompilerServices::IAsyncStateMachine>);
        }
    }
}
