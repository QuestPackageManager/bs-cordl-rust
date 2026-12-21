use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "LeaderboardEntryWithRankModel", feature = "BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel")]
    class LeaderboardEntryWithRankModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _User_k__BackingField: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel>,
            pub _Score_k__BackingField: crate::System::Nullable_1<i64>,
            pub _Rank_k__BackingField: crate::System::Nullable_1<i64>,
        }
        types {
            #[cfg(feature = "BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel")]
            pub UserModel = crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Rank() -> crate::System::Nullable_1<i64>;
            inst fn get_Score() -> crate::System::Nullable_1<i64>;
            inst fn get_User() -> __il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel>;
            inst fn set_Rank(value: crate::System::Nullable_1<i64>);
            inst fn set_Score(value: crate::System::Nullable_1<i64>);
            inst fn set_User(value: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "LeaderboardEntryWithRankModel/UserModel", feature = "BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel")]
    class LeaderboardEntryWithRankModel_UserModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _Id_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _FirstPartyXplatformUser_k__BackingField: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel>,
        }
        types {
            #[cfg(feature = "BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel+FirstPartyXplatformUserModel")]
            pub FirstPartyXplatformUserModel = crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_FirstPartyXplatformUser() -> __il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            inst fn set_FirstPartyXplatformUser(value: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel>);
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel+FirstPartyXplatformUserModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "LeaderboardEntryWithRankModel/UserModel/FirstPartyXplatformUserModel", feature = "BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel+FirstPartyXplatformUserModel")]
    class LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _Owners_k__BackingField: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel>,
        }
        types {
            #[cfg(feature = "BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel+FirstPartyXplatformUserModel+OwnersModel")]
            pub OwnersModel = crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Owners() -> __il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel>;
            inst fn set_Owners(value: __il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel+FirstPartyXplatformUserModel+OwnersModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "LeaderboardEntryWithRankModel/UserModel/FirstPartyXplatformUserModel/OwnersModel", feature = "BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel+FirstPartyXplatformUserModel+OwnersModel")]
    class LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _Nodes_k__BackingField: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel_NodesModel>>>,
        }
        types {
            #[cfg(feature = "BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel+FirstPartyXplatformUserModel+OwnersModel+NodesModel")]
            pub NodesModel = crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel_NodesModel;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Nodes() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel_NodesModel>>>;
            inst fn set_Nodes(value: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BeatSaber::Main::GraphQL::Models::LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel_NodesModel>>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel+FirstPartyXplatformUserModel+OwnersModel+NodesModel"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Models", "LeaderboardEntryWithRankModel/UserModel/FirstPartyXplatformUserModel/OwnersModel/NodesModel", feature = "BeatSaber+Main+GraphQL+Models+LeaderboardEntryWithRankModel+UserModel+FirstPartyXplatformUserModel+OwnersModel+NodesModel")]
    class LeaderboardEntryWithRankModel_UserModel_FirstPartyXplatformUserModel_OwnersModel_NodesModel: crate::OculusStudios::GraphQL::Client::GraphQLModel {
        fields {
            pub _Id_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Alias_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Alias() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Id() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Alias(value: __il::Gc<__il::Il2CppString>);
            inst fn set_Id(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
