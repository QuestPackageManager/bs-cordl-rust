use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+GraphQL+Queries+BSLeaderboardHealth")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Queries", "BSLeaderboardHealth", feature = "BeatSaber+Main+GraphQL+Queries+BSLeaderboardHealth")]
    class BSLeaderboardHealth: crate::OculusStudios::GraphQL::Client::GraphQLQueryOperation {
        methods {
            virtual(8) fn GetPersistedQueryID() -> u64;
            virtual(5) fn GetVariableNames() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
