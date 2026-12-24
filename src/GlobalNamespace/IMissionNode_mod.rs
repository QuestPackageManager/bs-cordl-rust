use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMissionNode")]
cordl_type! {
    #[il2cpp("", "IMissionNode", feature = "IMissionNode")]
    interface IMissionNode, contract = IMissionNode_Methods {
        methods {
            virtual(1) fn get_missionData() -> __il::Gc<crate::GlobalNamespace::MissionDataSO>;
            virtual(0) fn get_missionId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
