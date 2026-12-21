use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+SimpleMissionObjective")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "SimpleMissionObjective", feature = "BeatSaber+Destinations+SimpleMissionObjective")]
    class SimpleMissionObjective: __il::Il2CppObject {
        fields {
            pub _type: crate::BeatSaber::Destinations::MissionObjectiveType,
            pub _referenceValueComparisonType: crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType,
            pub _referenceValue: i32,
        }
        methods {
            ctor fn New(_cordl_type: crate::BeatSaber::Destinations::MissionObjectiveType, referenceValueComparisonType: crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType, referenceValue: i32);
            inst fn ToMissionObjective(collection: __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeCollection>) -> __il::Gc<crate::GlobalNamespace::MissionObjective>;
            inst fn _ctor(_cordl_type: crate::BeatSaber::Destinations::MissionObjectiveType, referenceValueComparisonType: crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType, referenceValue: i32) = ".ctor";
            inst fn get_referenceValue() -> i32;
            inst fn get_referenceValueComparisonType() -> crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType;
            inst fn get_type() -> crate::BeatSaber::Destinations::MissionObjectiveType;
        }
    }
}
