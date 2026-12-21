use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+QueryLeaderboardHealth")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "QueryLeaderboardHealth", feature = "BeatSaber+Main+Leaderboards+QueryLeaderboardHealth")]
    class QueryLeaderboardHealth: crate::OculusStudios::GraphQL::Client::QueryRequest {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
