use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionResultsViewController")]
cordl_type! {
    #[il2cpp("", "MissionResultsViewController", feature = "MissionResultsViewController")]
    class MissionResultsViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _failedBannerGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _clearedBannerGo: __il::Gc<crate::UnityEngine::GameObject>,
            pub _missionNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _songNameText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub _successIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _successIconGlow: __il::Gc<crate::UnityEngine::Sprite>,
            pub _successColor: crate::UnityEngine::Color,
            pub _failIcon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _failIconGlow: __il::Gc<crate::UnityEngine::Sprite>,
            pub _failColor: crate::UnityEngine::Color,
            pub _resultObjectiveListItemList: __il::Gc<crate::GlobalNamespace::ResultObjectiveListItemsList>,
            pub _continueButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _retryButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _levelClearedAudioClip: __il::Gc<crate::UnityEngine::AudioClip>,
            pub _levelClearedLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _fireworksController: __il::Gc<crate::GlobalNamespace::FireworksController>,
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer>,
            pub continueButtonPressedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionResultsViewController>>>,
            pub retryButtonPressedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionResultsViewController>>>,
            pub _missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>,
            pub _missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>,
            pub _startFireworksAfterDelayCoroutine: __il::Gc<crate::UnityEngine::Coroutine>,
        }
        consts {
            kCampaignMissionLocalizationKey: &'static str = "CAMPAIGN_MISSION";
        }
        methods {
            inst fn ContinueButtonPressed();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn Init(missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>, missionCompletionResults: __il::Gc<crate::GlobalNamespace::MissionCompletionResults>);
            ctor fn New();
            inst fn RetryButtonPressed();
            inst fn SetDataToUI();
            inst fn StartFireworksAfterDelay(delay: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
            inst fn add_continueButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionResultsViewController>>>);
            inst fn add_retryButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionResultsViewController>>>);
            inst fn remove_continueButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionResultsViewController>>>);
            inst fn remove_retryButtonPressedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionResultsViewController>>>);
        }
    }
}
