use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+GraphQL+InputTypes+IXOCBeatGamesUserUpsertData")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.InputTypes", "IXOCBeatGamesUserUpsertData", feature = "BeatSaber+Main+GraphQL+InputTypes+IXOCBeatGamesUserUpsertData")]
    interface IXOCBeatGamesUserUpsertData {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLInputObject,
        }
        methods {
            virtual(0) fn set_ClientMutationId(value: __il::Gc<__il::Il2CppString>);
            virtual(1) fn set_CountryCode(value: crate::System::Nullable_1<crate::BeatSaber::Main::GraphQL::Enums::ISOCountryCode>);
            virtual(2) fn set_Locale(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
