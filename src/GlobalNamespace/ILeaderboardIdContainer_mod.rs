use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ILeaderboardIdContainer")]
cordl_type! {
    #[il2cpp("", "ILeaderboardIdContainer", feature = "ILeaderboardIdContainer")]
    interface ILeaderboardIdContainer, contract = ILeaderboardIdContainer_Methods {
        methods {
            virtual(0) fn get_leaderboardIds() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::ILeaderboardIdData>>>;
        }
    }
}
