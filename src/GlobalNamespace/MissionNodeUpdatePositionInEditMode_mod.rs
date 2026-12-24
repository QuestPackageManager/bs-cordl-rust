use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionNodeUpdatePositionInEditMode")]
cordl_type! {
    #[il2cpp("", "MissionNodeUpdatePositionInEditMode", feature = "MissionNodeUpdatePositionInEditMode")]
    class MissionNodeUpdatePositionInEditMode: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionNodeConnection: __il::Gc<crate::GlobalNamespace::MissionNodeConnection>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
