use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionConnectionsGenerator")]
cordl_type! {
    #[il2cpp("", "MissionConnectionsGenerator", feature = "MissionConnectionsGenerator")]
    class MissionConnectionsGenerator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionNodesManager: __il::Gc<crate::GlobalNamespace::MissionNodesManager>,
            pub _nodeConnectionPref: __il::Gc<crate::GlobalNamespace::MissionNodeConnection>,
            pub _connectionsCanvas: __il::Gc<crate::UnityEngine::GameObject>,
            pub _missionNodes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MissionNode>>>,
        }
        methods {
            inst fn CreateConnectionBetweenNodes(parentMissionNode: __il::Gc<crate::GlobalNamespace::MissionNode>, childMissionNode: __il::Gc<crate::GlobalNamespace::MissionNode>) -> __il::Gc<crate::GlobalNamespace::MissionNodeConnection>;
            inst fn CreateConnections(missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>, visitedNodes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MissionNode>>>);
            inst fn CreateNodeConnections();
            ctor fn New();
            inst fn RemoveOldConnections();
            inst fn _ctor() = ".ctor";
            inst fn get__rootMissionNode() -> __il::Gc<crate::GlobalNamespace::MissionNode>;
        }
    }
}
