use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionNodeVisualController")]
cordl_type! {
    #[il2cpp("", "MissionNodeVisualController", feature = "MissionNodeVisualController")]
    class MissionNodeVisualController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionToggle: __il::Gc<crate::GlobalNamespace::MissionToggle>,
            pub _missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>,
            pub nodeWasSelectEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionNodeVisualController>>>,
            pub nodeWasDisplayedEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionNodeVisualController>>>,
            pub _selected: bool,
            pub _isInitialized: bool,
            pub _cleared: bool,
            pub _interactable: bool,
        }
        methods {
            inst fn Awake();
            inst fn ChangeNodeSelection(selected: bool);
            inst fn HandleMissionToggleSelectionDidChange(toggle: __il::Gc<crate::GlobalNamespace::MissionToggle>);
            inst fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnEnable();
            inst fn Reset();
            inst fn SetInteractable();
            inst fn SetMissionCleared();
            inst fn SetSelected(value: bool);
            inst fn Setup(cleared: bool, interactable: bool);
            inst fn SetupToggle();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_nodeWasDisplayedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionNodeVisualController>>>);
            inst fn add_nodeWasSelectEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionNodeVisualController>>>);
            inst fn get_cleared() -> bool;
            inst fn get_interactable() -> bool;
            inst fn get_isInitialized() -> bool;
            inst fn get_missionNode() -> __il::Gc<crate::GlobalNamespace::MissionNode>;
            inst fn get_selected() -> bool;
            inst fn remove_nodeWasDisplayedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionNodeVisualController>>>);
            inst fn remove_nodeWasSelectEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionNodeVisualController>>>);
        }
    }
}
