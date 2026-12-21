use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+UpsertUserMutation")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "UpsertUserMutation", feature = "BeatSaber+Main+Leaderboards+UpsertUserMutation")]
    class UpsertUserMutation: crate::OculusStudios::GraphQL::Client::MutationRequest_1<__il::Gc<crate::BeatSaber::Main::GraphQL::InputTypes::XOCBeatGamesUserUpsertData>> {
        methods {
            ctor fn New(settings: crate::BeatSaber::Settings::Settings);
            inst fn _ctor(settings: crate::BeatSaber::Settings::Settings) = ".ctor";
        }
    }
}
