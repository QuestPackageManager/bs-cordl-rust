use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionNodeSelectionManager")]
cordl_type! {
    #[il2cpp("", "MissionNodeSelectionManager", feature = "MissionNodeSelectionManager")]
    class MissionNodeSelectionManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionNodesManager: __il::Gc<crate::GlobalNamespace::MissionNodesManager>,
            pub didSelectMissionNodeEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionNodeVisualController>>>,
            pub _missionNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionNode>>>,
            pub _selectedNode: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>,
        }
        methods {
            inst fn DeselectSelectedNode();
            inst fn HandleNodeWasDisplayed(missionNode: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>);
            inst fn HandleNodeWasSelect(missionNode: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectMissionNodeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionNodeVisualController>>>);
            inst fn remove_didSelectMissionNodeEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MissionNodeVisualController>>>);
        }
    }
}
