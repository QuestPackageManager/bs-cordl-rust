use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnergyMissionObjectiveChecker")]
cordl_type! {
    #[il2cpp("", "EnergyMissionObjectiveChecker", feature = "EnergyMissionObjectiveChecker")]
    class EnergyMissionObjectiveChecker: crate::GlobalNamespace::MissionObjectiveChecker, marker = UnityObject {
        fields {
            pub _energyCounter: __il::Gc<crate::GlobalNamespace::GameEnergyCounter>,
        }
        methods {
            inst fn CheckAndUpdateStatus();
            inst fn HandleEnergyDidChange(energy: f32);
            virtual(4) fn Init();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
        }
    }
}
