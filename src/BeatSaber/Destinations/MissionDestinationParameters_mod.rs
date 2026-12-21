use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+MissionDestinationParameters")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "MissionDestinationParameters", feature = "BeatSaber+Destinations+MissionDestinationParameters")]
    class MissionDestinationParameters: __il::Il2CppObject {
        fields {
            pub objectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::Destinations::SimpleMissionObjective>>>,
        }
        methods {
            ctor fn New(objectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::Destinations::SimpleMissionObjective>>>);
            inst fn _ctor(objectives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatSaber::Destinations::SimpleMissionObjective>>>) = ".ctor";
        }
    }
}
