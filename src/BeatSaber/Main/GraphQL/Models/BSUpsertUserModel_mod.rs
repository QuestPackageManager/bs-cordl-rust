use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+GraphQL+Models+BSUpsertUserModel")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "BSUpsertUserModel", feature = "BeatSaber+Main+GraphQL+Models+BSUpsertUserModel")]
    class BSUpsertUserModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _XocBeatGamesUserUpsert_k__BackingField: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSUpsertUserModel_XocBeatGamesUserUpsertModel>,
        }
        types {
            #[cfg(feature = "BeatSaber+Main+GraphQL+Models+BSUpsertUserModel+XocBeatGamesUserUpsertModel")]
            pub XocBeatGamesUserUpsertModel = crate::BeatSaber::Main::GraphQL::Models::BSUpsertUserModel_XocBeatGamesUserUpsertModel;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_XocBeatGamesUserUpsert() -> __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSUpsertUserModel_XocBeatGamesUserUpsertModel>;
            inst fn set_XocBeatGamesUserUpsert(value: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSUpsertUserModel_XocBeatGamesUserUpsertModel>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+Models+BSUpsertUserModel+XocBeatGamesUserUpsertModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "BSUpsertUserModel/XocBeatGamesUserUpsertModel", feature = "BeatSaber+Main+GraphQL+Models+BSUpsertUserModel+XocBeatGamesUserUpsertModel")]
    class BSUpsertUserModel_XocBeatGamesUserUpsertModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _BeatGamesUser_k__BackingField: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSUpsertUserModel_XocBeatGamesUserUpsertModel_BeatGamesUserModel>,
        }
        types {
            #[cfg(feature = "BeatSaber+Main+GraphQL+Models+BSUpsertUserModel+XocBeatGamesUserUpsertModel+BeatGamesUserModel")]
            pub BeatGamesUserModel = crate::BeatSaber::Main::GraphQL::Models::BSUpsertUserModel_XocBeatGamesUserUpsertModel_BeatGamesUserModel;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_BeatGamesUser() -> __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSUpsertUserModel_XocBeatGamesUserUpsertModel_BeatGamesUserModel>;
            inst fn set_BeatGamesUser(value: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::BSUpsertUserModel_XocBeatGamesUserUpsertModel_BeatGamesUserModel>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+Models+BSUpsertUserModel+XocBeatGamesUserUpsertModel+BeatGamesUserModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "BSUpsertUserModel/XocBeatGamesUserUpsertModel/BeatGamesUserModel", feature = "BeatSaber+Main+GraphQL+Models+BSUpsertUserModel+XocBeatGamesUserUpsertModel+BeatGamesUserModel")]
    class BSUpsertUserModel_XocBeatGamesUserUpsertModel_BeatGamesUserModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _Id_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
