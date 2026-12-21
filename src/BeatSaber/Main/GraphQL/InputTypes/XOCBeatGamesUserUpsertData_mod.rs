use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+GraphQL+InputTypes+XOCBeatGamesUserUpsertData")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.GraphQL.InputTypes", "XOCBeatGamesUserUpsertData", feature = "BeatSaber+Main+GraphQL+InputTypes+XOCBeatGamesUserUpsertData")]
    class XOCBeatGamesUserUpsertData: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Main::GraphQL::InputTypes::IXOCBeatGamesUserUpsertData,
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLInputObject,
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLInputSupportsClientMutationId,
        }
        fields {
            pub _params: __il::Gc<crate::System::Collections::Generic::SortedDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn GetParams() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppObject>>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn set_ClientMutationId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CountryCode(value: crate::System::Nullable_1<crate::BeatSaber::Main::GraphQL::Enums::ISOCountryCode>);
            inst fn set_Locale(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
