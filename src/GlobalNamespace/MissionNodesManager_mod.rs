use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionNodesManager")]
cordl_type! {
    #[il2cpp("", "MissionNodesManager", feature = "MissionNodesManager")]
    class MissionNodesManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IMissionNodesManager,
        }
        fields {
            pub _rootMissionNode: __il::Gc<crate::GlobalNamespace::MissionNode>,
            pub _finalMissionNode: __il::Gc<crate::GlobalNamespace::MissionNode>,
            pub _missionStagesManager: __il::Gc<crate::GlobalNamespace::MissionStagesManager>,
            pub _connectionsParentObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _missionNodesParentObject: __il::Gc<crate::UnityEngine::GameObject>,
            pub _missionProgressModel: __il::Gc<crate::GlobalNamespace::CampaignProgressModel>,
            pub _allMissionNodeConnections: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionNodeConnection>>>,
            pub _allMissionNodes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionNode>>>,
            pub _isInitialized: bool,
        }
        methods {
            inst fn Awake();
            inst fn DidFirstLockedMissionStageChange() -> bool;
            inst fn GetAllMissionNodes_0() = "GetAllMissionNodes";
            inst fn GetAllMissionNodes_MissionNode_HashSet_1_1(node: __il::Gc<crate::GlobalNamespace::MissionNode>, visited: __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::MissionNode>>>) -> __il::Gc<crate::System::Collections::Generic::HashSet_1<__il::Gc<crate::GlobalNamespace::MissionNode>>> = "GetAllMissionNodes";
            inst fn GetMissionNodeWithModelClearedStateInconsistency() -> __il::Gc<crate::GlobalNamespace::MissionNode>;
            inst fn GetNewEnabledConnection() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionNodeConnection>>>;
            inst fn GetTopMostNotClearedMissionNode() -> __il::Gc<crate::GlobalNamespace::MissionNode>;
            inst fn IMissionNodesManager_get_allMissionNodes() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::GlobalNamespace::IMissionNode>>> = "IMissionNodesManager.get_allMissionNodes";
            inst fn IMissionNodesManager_get_finalMissionNode() -> __il::Gc<crate::GlobalNamespace::IMissionNode> = "IMissionNodesManager.get_finalMissionNode";
            inst fn IsNodeInteractable(node: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>, parentCleared: bool) -> bool;
            inst fn MissionWasCleared(missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>) -> bool;
            ctor fn New();
            inst fn RegisterAllNodes();
            inst fn ResetAllNodes();
            inst fn SetupNodeConnections();
            inst fn SetupNodeMap();
            inst fn SetupNodeTree(node: __il::Gc<crate::GlobalNamespace::MissionNodeVisualController>, parentCleared: bool);
            inst fn SetupStages();
            inst fn UpdateStageLockText();
            inst fn _ctor() = ".ctor";
            inst fn get_IsInitialized() -> bool;
            inst fn get_allMissionNodes() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionNode>>>;
            inst fn get_finalMissionNode() -> __il::Gc<crate::GlobalNamespace::MissionNode>;
            inst fn get_missionProgressModel() -> __il::Gc<crate::GlobalNamespace::CampaignProgressModel>;
            inst fn get_missionStagesManager() -> __il::Gc<crate::GlobalNamespace::MissionStagesManager>;
            inst fn get_rootMissionNode() -> __il::Gc<crate::GlobalNamespace::MissionNode>;
        }
    }
}
