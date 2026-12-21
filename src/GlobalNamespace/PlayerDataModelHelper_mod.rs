use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerDataModelHelper")]
cordl_type! {
    #[il2cpp("", "PlayerDataModelHelper", feature = "PlayerDataModelHelper")]
    class PlayerDataModelHelper: __il::Il2CppObject {
        methods {
            static fn ToPlayerAllOverallStatsData_PlayerAllOverallStatsData2(playerAllOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData>) -> __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerAllOverallStatsData> = "ToPlayerAllOverallStatsData";
            static fn ToPlayerAllOverallStatsData_PlayerSaveDataV1_0_1_PlayerAllOverallStatsData1(playerAllOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerAllOverallStatsData>) -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData> = "ToPlayerAllOverallStatsData";
            static fn ToPlayerAllOverallStatsData_PlayerSaveData_PlayerAllOverallStatsData0(playerAllOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerAllOverallStatsData>) -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData> = "ToPlayerAllOverallStatsData";
            static fn ToPlayerOverallStatsData(playerOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData>) -> __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>;
            static fn ToPlayerOverallStats_PlayerSaveDataV1_0_1_PlayerOverallStatsData1(playerAllOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveDataV1_0_1_PlayerOverallStatsData>) -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData> = "ToPlayerOverallStats";
            static fn ToPlayerOverallStats_PlayerSaveData_PlayerOverallStatsData0(playerAllOverallStatsData: __il::Gc<crate::GlobalNamespace::PlayerSaveData_PlayerOverallStatsData>) -> __il::Gc<crate::GlobalNamespace::PlayerAllOverallStatsData_PlayerOverallStatsData> = "ToPlayerOverallStats";
        }
    }
}
