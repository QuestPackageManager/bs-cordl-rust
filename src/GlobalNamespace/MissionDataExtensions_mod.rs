use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionDataExtensions")]
cordl_type! {
    #[il2cpp("", "MissionDataExtensions", feature = "MissionDataExtensions")]
    class MissionDataExtensions: __il::Il2CppObject {
        consts {
            kMaxMissionObjectiveTypeLocalizationKey: &'static str = "MAX_MISSION_OBJECTIVE_TYPE";
            kMinMissionObjectiveTypeLocalizationKey: &'static str = "MIN_MISSION_OBJECTIVE_TYPE";
        }
        methods {
            static fn Name(comparisonType: crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
