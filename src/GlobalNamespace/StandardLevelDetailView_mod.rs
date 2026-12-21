use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandardLevelDetailView")]
cordl_type! {
    #[il2cpp("", "StandardLevelDetailView", feature = "StandardLevelDetailView")]
    class StandardLevelDetailView: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _actionButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _actionButtonText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _practiceButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _levelParamsPanel: __il::Gc<crate::GlobalNamespace::LevelParamsPanel>,
            pub _levelParamsPanelCanvasGroup: __il::Gc<crate::UnityEngine::CanvasGroup>,
            pub _beatmapDifficultySegmentedControlController: __il::Gc<crate::GlobalNamespace::BeatmapDifficultySegmentedControlController>,
            pub _beatmapCharacteristicSegmentedControlController: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSegmentedControlController>,
            pub _favoriteToggle: __il::Gc<crate::UnityEngine::UI::Toggle>,
            pub _buttonsWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _loadingControl: __il::Gc<crate::GlobalNamespace::LoadingControl>,
            pub _beatmapLevelVersionsWrapper: __il::Gc<crate::UnityEngine::GameObject>,
            pub _beatmapLevelVersionText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _beatmapLevelDataVersionText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _beatmapDataLoader: __il::Gc<crate::GlobalNamespace::BeatmapDataLoader>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub _tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub _settingsManager: __il::Gc<crate::GlobalNamespace::SettingsManager>,
            pub _beatmapLevelsEntitlementModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsEntitlementModel>,
            pub didChangeDifficultyBeatmapEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::StandardLevelDetailView>>>,
            pub didFavoriteToggleChangeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UI::Toggle>>>,
            pub _beatmapKey_k__BackingField: crate::GlobalNamespace::BeatmapKey,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask,
            pub _playerData: __il::Gc<crate::GlobalNamespace::PlayerData>,
            pub _toggleBinder: __il::Gc<crate::HMUI::ToggleBinder>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _checkExistsCancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _levelParamsPanelCanvasGroupTween: __il::Gc<crate::Tweening::Tween>,
        }
        methods {
            inst fn Awake();
            inst fn CalculateAndSetContent();
            inst fn CalculateAndSetContentAsync(beatmapKey: crate::GlobalNamespace::BeatmapKey, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn CheckIfBeatmapLevelDataExists();
            inst fn CheckIfBeatmapLevelDataExistsAsync(beatmapLevelId: __il::Gc<__il::Il2CppString>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ClearBeatmapLevel();
            inst fn ClearContent();
            inst fn CreateBeatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn HandleBeatmapCharacteristicSegmentedControlControllerDidSelectBeatmapCharacteristic(controller: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSegmentedControlController>, beatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>);
            inst fn HandleBeatmapDifficultySegmentedControlControllerDidSelectDifficulty(controller: __il::Gc<crate::GlobalNamespace::BeatmapDifficultySegmentedControlController>, difficulty: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn HandleBeatmapLevelsModelLevelDownloadingUpdate(levelDownloadingUpdate: crate::GlobalNamespace::BeatmapLevelLoader_LevelDownloadingUpdate);
            inst fn HandleDidPressRefreshButton();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn RefreshContent();
            inst fn SetBeatmapLevelVersions();
            inst fn SetContentForBeatmapData();
            inst fn SetContent_1() = "SetContent";
            inst fn SetContent_BeatmapLevel_BeatmapDifficultyMask_HashSet_1_BeatmapDifficulty_BeatmapCharacteristicSO_PlayerData0(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, allowedBeatmapDifficultyMask: crate::GlobalNamespace::BeatmapDifficultyMask, notAllowedCharacteristics: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>, defaultDifficulty: crate::GlobalNamespace::BeatmapDifficulty, defaultBeatmapCharacteristic: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>, playerData: __il::Gc<crate::GlobalNamespace::PlayerData>) = "SetContent";
            inst fn SetData(notesCount: i32, obstaclesCount: i32, bombsCount: i32, songLength: f32);
            inst fn ShowContent(contentType: crate::GlobalNamespace::StandardLevelDetailViewController_ContentType, progress: f32);
            inst fn TriggerEvent();
            inst fn _Awake_b__47_0(_cordl__: bool) = "<Awake>b__47_0";
            inst fn _CalculateAndSetContentAsync_b__63_0(value: f32) = "<CalculateAndSetContentAsync>b__63_0";
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeDifficultyBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::StandardLevelDetailView>>>);
            inst fn add_didFavoriteToggleChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UI::Toggle>>>);
            inst fn get_actionButton() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn get_beatmapKey() -> crate::GlobalNamespace::BeatmapKey;
            inst fn get_practiceButton() -> __il::Gc<crate::UnityEngine::UI::Button>;
            inst fn remove_didChangeDifficultyBeatmapEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::StandardLevelDetailView>>>);
            inst fn remove_didFavoriteToggleChangeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::UI::Toggle>>>);
            inst fn set_actionButtonText(value: __il::Gc<__il::Il2CppString>);
            inst fn set_beatmapKey(value: crate::GlobalNamespace::BeatmapKey);
            inst fn set_hidePracticeButton(value: bool);
        }
    }
}
