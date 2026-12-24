use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalLeaderboardTableView")]
cordl_type! {
    #[il2cpp("", "LocalLeaderboardTableView", feature = "LocalLeaderboardTableView")]
    class LocalLeaderboardTableView: crate::GlobalNamespace::LeaderboardTableView, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn SetScores(scores: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LocalLeaderboardsModel_ScoreData>>>, specialScorePos: i32, maxNumberOfCells: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
