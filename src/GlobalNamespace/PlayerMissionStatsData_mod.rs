use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerMissionStatsData")]
cordl_type! {
    #[il2cpp("", "PlayerMissionStatsData", feature = "PlayerMissionStatsData")]
    class PlayerMissionStatsData: __il::Il2CppObject {
        fields {
            pub _missionId: __il::Gc<__il::Il2CppString>,
            pub _cleared: bool,
        }
        methods {
            ctor fn New(missionId: __il::Gc<__il::Il2CppString>, cleared: bool);
            inst fn _ctor(missionId: __il::Gc<__il::Il2CppString>, cleared: bool) = ".ctor";
            inst fn get_cleared() -> bool;
            inst fn get_missionId() -> __il::Gc<__il::Il2CppString>;
            inst fn set_cleared(value: bool);
        }
    }
}
