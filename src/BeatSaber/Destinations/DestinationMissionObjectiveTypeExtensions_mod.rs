use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+DestinationMissionObjectiveTypeExtensions")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "DestinationMissionObjectiveTypeExtensions", feature = "BeatSaber+Destinations+DestinationMissionObjectiveTypeExtensions")]
    class DestinationMissionObjectiveTypeExtensions: __il::Il2CppObject {
        methods {
            static fn ToObjectiveName(missionObjectiveType: crate::BeatSaber::Destinations::MissionObjectiveType) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
