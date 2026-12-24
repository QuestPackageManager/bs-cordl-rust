use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionSelectionMapViewController")]
cordl_type! {
    #[il2cpp("", "MissionSelectionMapViewController", feature = "MissionSelectionMapViewController")]
    class MissionSelectionMapViewController: crate::HMUI::ViewController, marker = UnityObject {
        fields {
            pub _mapScrollView: __il::Gc<crate::HMUI::ScrollView>,
            pub _missionNodeSelectionManager: __il::Gc<crate::GlobalNamespace::MissionNodeSelectionManager>,
            pub _missionMapAnimationController: __il::Gc<crate::GlobalNamespace::MissionMapAnimationController>,
            pub _songPreviewPlayer: __il::Gc<crate::GlobalNamespace::SongPreviewPlayer>,
            pub _perceivedLoudnessPerLevelModel: __il::Gc<crate::GlobalNamespace::PerceivedLoudnessPerLevelModel>,
            pub _audioClipAsyncLoader: __il::Gc<crate::GlobalNamespace::AudioClipAsyncLoader>,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub didSelectMissionLevelEvent: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionSelectionMapViewController>, __il::Gc<crate::GlobalNamespace::MissionNode>>>,
            pub _selectedMissionNode: __il::Gc<crate::GlobalNamespace::MissionNode>,
        }
        methods {
            inst fn DeselectSelectedNode();
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleMissionNodeSelectionManagerDidSelectMissionNode(missionNodeVisualController: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>);
            ctor fn New();
            inst fn ShowMissionClearedAnimation(finishCallback: __il::Gc<crate::System::Action>);
            inst fn SongPlayerCrossfadeToLevelAsync(level: __il::Gc<crate::GlobalNamespace::BeatmapLevel>);
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectMissionLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionSelectionMapViewController>, __il::Gc<crate::GlobalNamespace::MissionNode>>>);
            inst fn get_animatedUpdateIsRequired() -> bool;
            inst fn remove_didSelectMissionLevelEvent(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::GlobalNamespace::MissionSelectionMapViewController>, __il::Gc<crate::GlobalNamespace::MissionNode>>>);
        }
    }
}
