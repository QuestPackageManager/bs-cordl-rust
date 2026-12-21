use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjectiveResult")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveResult", feature = "MissionObjectiveResult")]
    class MissionObjectiveResult: __il::Il2CppObject {
        fields {
            pub _missionObjective_k__BackingField: __il::Gc<crate::GlobalNamespace::MissionObjective>,
            pub _cleared_k__BackingField: bool,
            pub _value_k__BackingField: i32,
        }
        methods {
            ctor fn New(missionObjective: __il::Gc<crate::GlobalNamespace::MissionObjective>, cleared: bool, value: i32);
            inst fn _ctor(missionObjective: __il::Gc<crate::GlobalNamespace::MissionObjective>, cleared: bool, value: i32) = ".ctor";
            inst fn get_cleared() -> bool;
            inst fn get_missionObjective() -> __il::Gc<crate::GlobalNamespace::MissionObjective>;
            inst fn get_value() -> i32;
            inst fn set_cleared(value: bool);
            inst fn set_missionObjective(value: __il::Gc<crate::GlobalNamespace::MissionObjective>);
            inst fn set_value(value: i32);
        }
    }
}
