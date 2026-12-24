use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HandsMovementMissionObjectiveChecker")]
cordl_type! {
    #[il2cpp("", "HandsMovementMissionObjectiveChecker", feature = "HandsMovementMissionObjectiveChecker")]
    class HandsMovementMissionObjectiveChecker: crate::GlobalNamespace::SimpleValueMissionObjectiveChecker, marker = UnityObject {
        fields {
            pub _saberActivityCounter: __il::Gc<crate::GlobalNamespace::SaberActivityCounter>,
        }
        methods {
            inst fn HandleTotalDistanceDidChange(distance: f32);
            virtual(4) fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
