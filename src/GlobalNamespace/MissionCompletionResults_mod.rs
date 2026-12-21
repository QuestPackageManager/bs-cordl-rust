use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionCompletionResults")]
cordl_type! {
    #[il2cpp("", "MissionCompletionResults", feature = "MissionCompletionResults")]
    class MissionCompletionResults: __il::Il2CppObject {
        fields {
            pub levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>,
            pub missionObjectiveResults: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjectiveResult>>>,
        }
        methods {
            ctor fn New(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, missionObjectiveResults: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjectiveResult>>>);
            inst fn _ctor(levelCompletionResults: __il::Gc<crate::GlobalNamespace::LevelCompletionResults>, missionObjectiveResults: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjectiveResult>>>) = ".ctor";
            inst fn get_IsMissionComplete() -> bool;
        }
    }
}
