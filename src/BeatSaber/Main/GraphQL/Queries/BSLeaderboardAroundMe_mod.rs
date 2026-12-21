use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+GraphQL+Queries+BSLeaderboardAroundMe")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.Queries", "BSLeaderboardAroundMe", feature = "BeatSaber+Main+GraphQL+Queries+BSLeaderboardAroundMe")]
    class BSLeaderboardAroundMe: crate::OculusStudios::GraphQL::Client::GraphQLQueryOperation {
        methods {
            virtual(8) fn GetPersistedQueryID() -> u64;
            virtual(5) fn GetVariableNames() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Characteristic() -> crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapCharacteristic;
            inst fn get_Difficulty() -> crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapDifficulty;
            inst fn get_First() -> crate::System::Nullable_1<i64>;
            inst fn get_ModifierMask() -> i64;
            inst fn get_Order() -> __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::IXOCBeatGamesBeatmapLeaderboardEntryOrder>;
            inst fn get_SongClientId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_User() -> __il::Gc<__il::Il2CppString>;
            inst fn set_Characteristic(value: crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapCharacteristic);
            inst fn set_Difficulty(value: crate::BeatSaber::Main::GraphQL::Enums::XOCBeatGamesBeatmapDifficulty);
            inst fn set_First(value: crate::System::Nullable_1<i64>);
            inst fn set_ModifierMask(value: i64);
            inst fn set_Order(value: __il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::IXOCBeatGamesBeatmapLeaderboardEntryOrder>);
            inst fn set_SongClientId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_User(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
