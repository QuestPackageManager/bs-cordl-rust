use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionNodeGizmos")]
cordl_type! {
    #[il2cpp("", "MissionNodeGizmos", feature = "MissionNodeGizmos")]
    class MissionNodeGizmos: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionNode: __il::Gc<crate::GlobalNamespace::MissionNode>,
            pub _gameplayModifiersModel: __il::Gc<crate::GlobalNamespace::GameplayModifiersModelSO>,
            pub _missionProgressModel: __il::Gc<crate::GlobalNamespace::CampaignProgressModel>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
