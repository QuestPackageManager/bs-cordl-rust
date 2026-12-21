use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+GraphQL+Mutations+BSUpsertLeaderboardEntry")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Mutations", "BSUpsertLeaderboardEntry", feature = "BeatSaber+Main+GraphQL+Mutations+BSUpsertLeaderboardEntry")]
    class BSUpsertLeaderboardEntry: crate::OculusStudios::GraphQL::Client::GraphQLMutationOperation {
        methods {
            virtual(8) fn GetPersistedQueryID() -> u64;
            virtual(5) fn GetVariableNames() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Data() -> __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::IXOCBeatGamesBeatmapLeaderboardEntryUpsertData>;
            inst fn set_Data(value: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::IXOCBeatGamesBeatmapLeaderboardEntryUpsertData>);
        }
    }
}
