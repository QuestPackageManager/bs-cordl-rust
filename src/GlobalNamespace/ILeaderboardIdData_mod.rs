use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILeaderboardIdData")]
cordl_type! {
    #[il2cpp("", "ILeaderboardIdData", feature = "ILeaderboardIdData")]
    interface ILeaderboardIdData, contract = ILeaderboardIdData_Methods {
        methods {
            virtual(0) fn get_difficultyBeatmapId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
