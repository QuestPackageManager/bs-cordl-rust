use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionClearedEnvironmentEffect")]
cordl_type! {
    #[il2cpp("", "MissionClearedEnvironmentEffect", feature = "MissionClearedEnvironmentEffect")]
    class MissionClearedEnvironmentEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _missionObjectiveCheckersManager: __il::Gc<crate::GlobalNamespace::MissionObjectiveCheckersManager>,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
        }
        methods {
            inst fn Awake();
            inst fn HandleMissionObjectiveCheckersManagerObjectiveWasCleared();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
