use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+GraphQL+Models+BSLeaderboardHealthModel")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "BSLeaderboardHealthModel", feature = "BeatSaber+Main+GraphQL+Models+BSLeaderboardHealthModel")]
    class BSLeaderboardHealthModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _XocBeatGamesLeaderboardHealth_k__BackingField: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSLeaderboardHealthModel_XocBeatGamesLeaderboardHealthModel>,
        }
        types {
            #[cfg(feature = "BeatSaber+Main+GraphQL+Models+BSLeaderboardHealthModel+XocBeatGamesLeaderboardHealthModel")]
            pub XocBeatGamesLeaderboardHealthModel = crate::BeatSaber::Main::GraphQL::Models::BSLeaderboardHealthModel_XocBeatGamesLeaderboardHealthModel;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_XocBeatGamesLeaderboardHealth() -> __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSLeaderboardHealthModel_XocBeatGamesLeaderboardHealthModel>;
            inst fn set_XocBeatGamesLeaderboardHealth(value: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSLeaderboardHealthModel_XocBeatGamesLeaderboardHealthModel>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+Models+BSLeaderboardHealthModel+XocBeatGamesLeaderboardHealthModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "BSLeaderboardHealthModel/XocBeatGamesLeaderboardHealthModel", feature = "BeatSaber+Main+GraphQL+Models+BSLeaderboardHealthModel+XocBeatGamesLeaderboardHealthModel")]
    class BSLeaderboardHealthModel_XocBeatGamesLeaderboardHealthModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _Status_k__BackingField: crate::System::Nullable_1<crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesHealthCheckStatusValue>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Status() -> crate::System::Nullable_1<crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesHealthCheckStatusValue>;
            inst fn set_Status(value: crate::System::Nullable_1<crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesHealthCheckStatusValue>);
        }
    }
}
