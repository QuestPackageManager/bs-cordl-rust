use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+GraphQL+Models+BSUpsertLeaderboardEntryModel")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "BSUpsertLeaderboardEntryModel", feature = "BeatSaber+Main+GraphQL+Models+BSUpsertLeaderboardEntryModel")]
    class BSUpsertLeaderboardEntryModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _XocBeatGamesBeatmapLeaderboardEntryUpsert_k__BackingField: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSUpsertLeaderboardEntryModel_XocBeatGamesBeatmapLeaderboardEntryUpsertModel>,
        }
        types {
            #[cfg(feature = "BeatSaber+Main+GraphQL+Models+BSUpsertLeaderboardEntryModel+XocBeatGamesBeatmapLeaderboardEntryUpsertModel")]
            pub XocBeatGamesBeatmapLeaderboardEntryUpsertModel = crate::BeatSaber::Main::GraphQL::Models::BSUpsertLeaderboardEntryModel_XocBeatGamesBeatmapLeaderboardEntryUpsertModel;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_XocBeatGamesBeatmapLeaderboardEntryUpsert() -> __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSUpsertLeaderboardEntryModel_XocBeatGamesBeatmapLeaderboardEntryUpsertModel>;
            inst fn set_XocBeatGamesBeatmapLeaderboardEntryUpsert(value: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSUpsertLeaderboardEntryModel_XocBeatGamesBeatmapLeaderboardEntryUpsertModel>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+Models+BSUpsertLeaderboardEntryModel+XocBeatGamesBeatmapLeaderboardEntryUpsertModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "BSUpsertLeaderboardEntryModel/XocBeatGamesBeatmapLeaderboardEntryUpsertModel", feature = "BeatSaber+Main+GraphQL+Models+BSUpsertLeaderboardEntryModel+XocBeatGamesBeatmapLeaderboardEntryUpsertModel")]
    class BSUpsertLeaderboardEntryModel_XocBeatGamesBeatmapLeaderboardEntryUpsertModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _ClientMutationId_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ClientMutationId() -> __il::Gc<__il::Il2CppString>;
            inst fn set_ClientMutationId(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
