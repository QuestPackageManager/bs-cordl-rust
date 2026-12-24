use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionNodeNameGenerator")]
cordl_type! {
    #[il2cpp("", "MissionNodeNameGenerator", feature = "MissionNodeNameGenerator")]
    class MissionNodeNameGenerator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionNodesManager: __il::Gc<crate::GlobalNamespace::MissionNodesManager>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
