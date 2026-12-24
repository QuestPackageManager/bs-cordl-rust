use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ResultsViewController")]
cordl_type! {
    #[il2cpp("", "ResultsViewController", feature = "ResultsViewController")]
    class ResultsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _restartButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _clearedPanel: __il::Gc<crate::UnityEngine::GameObject>,
            pub _scoreText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _newHighScoreText: __il::Gc<crate::UnityEngine::GameObject>,
            pub _rankText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _goodCutsPercentageText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _comboText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _clearedBannerGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _failedBannerGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _levelClearedAudioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _fireworksController: __il::Gc<crate::GlobalNamespace::FireworksController>,
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer>,
            pub _menuDestinationRequest: __il::Gc<crate::GlobalNamespace::MenuDestination>,
            pub continueButtonPressedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ResultsViewController>>>,
            pub restartButtonPressedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ResultsViewController>>>,
            pub _levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>,
            pub _transformedBeatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>,
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
            pub _beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>,
            pub _startFireworksAfterDelayCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub _newHighScore: bool,
            pub _practice: bool,
        }
        methods {
            inst fn ContinueButtonPressed();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn Init(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, transformedBeatmapData: __il::Gc<crate::GlobalNamespace::IReadonlyBeatmapData>, beatmapKey: __il::ByRef<crate::GlobalNamespace::BeatmapKey>, beatmapLevel: __il::Gc<crate::GlobalNamespace::BeatmapLevel>, practice: bool, newHighScore: bool);
            ctor fn New();
            inst fn ProcessMenuDestinationRequest(menuDestination: __il::Gc<crate::GlobalNamespace::MenuDestination>);
            inst fn RestartButtonPressed();
            inst fn SetDataToUI();
            inst fn StartFireworksAfterDelay(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn add_continueButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ResultsViewController>>>);
            inst fn add_restartButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ResultsViewController>>>);
            inst fn get_practice() -> bool;
            inst fn remove_continueButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ResultsViewController>>>);
            inst fn remove_restartButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::ResultsViewController>>>);
        }
    }
}
