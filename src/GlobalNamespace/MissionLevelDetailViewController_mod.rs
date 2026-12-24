use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionLevelDetailViewController")]
cordl_type! {
    #[il2cpp("", "MissionLevelDetailViewController", feature = "MissionLevelDetailViewController")]
    class MissionLevelDetailViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub _playButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _levelBar: __il::Gc<crate::GlobalNamespace::LevelBar>,
            pub _objectiveListItems: __il::Gc<crate::GlobalNamespace::ObjectiveListItemsList>,
            pub _gameplayModifierInfoListItemsList: __il::Gc<crate::GlobalNamespace::GameplayModifierInfoListItemsList>,
            pub _modifiersPanelGO: __il::Gc<crate::UnityEngine::GameObject>,
            pub didPressPlayButtonEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionLevelDetailViewController>>>,
            pub _missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>,
        }
        consts {
            kCampaignFinishLevelLocalizationKey: &'static str = "CAMPAIGN_FINISH_LEVEL";
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            ctor fn New();
            inst fn PlayButtonPressed();
            inst fn RefreshContent();
            inst fn Setup(missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>);
            inst fn _ctor() = ".ctor";
            inst fn add_didPressPlayButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionLevelDetailViewController>>>);
            inst fn get_missionNode() -> __il::Gc<crate::GlobalNamespace::MissionNode>;
            inst fn remove_didPressPlayButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionLevelDetailViewController>>>);
        }
    }
}
