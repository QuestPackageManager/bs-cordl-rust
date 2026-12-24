use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionSelectionNavigationController")]
cordl_type! {
    #[il2cpp("", "MissionSelectionNavigationController", feature = "MissionSelectionNavigationController")]
    class MissionSelectionNavigationController: crate::HMUI::NavigationController, marker = UnityObject {
        fields {
            pub _missionSelectionMapViewController: __il::Gc<crate::GlobalNamespace::MissionSelectionMapViewController>,
            pub _missionLevelDetailViewController: __il::Gc<crate::GlobalNamespace::MissionLevelDetailViewController>,
            pub didPressPlayButtonEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionSelectionNavigationController>>>,
        }
        methods {
            virtual(5) fn DidActivate(firstActivation: bool, addedToHierarchy: bool, screenSystemEnabling: bool);
            virtual(6) fn DidDeactivate(removedFromHierarchy: bool, screenSystemDisabling: bool);
            inst fn HandleMissionLevelDetailViewControllerDidPressPlayButton(viewController: __il::Gc<crate::GlobalNamespace::MissionLevelDetailViewController>);
            inst fn HandleMissionSelectionMapViewControllerDidSelectMissionLevel(viewController: __il::Gc<crate::GlobalNamespace::MissionSelectionMapViewController>, missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>);
            ctor fn New();
            inst fn PresentMissionClearedIfNeeded(finishedCallback: __il::Gc<crate::System::Action_1<bool>>);
            inst fn _ctor() = ".ctor";
            inst fn add_didPressPlayButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionSelectionNavigationController>>>);
            inst fn get_selectedMissionNode() -> __il::Gc<crate::GlobalNamespace::MissionNode>;
            inst fn remove_didPressPlayButtonEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionSelectionNavigationController>>>);
        }
    }
}
