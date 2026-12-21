use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+GraphQL+GraphQLClientEvents")]
cordl_type! {
    #[il2cpp("BeatSaber.GraphQL", "GraphQLClientEvents", feature = "BeatSaber+GraphQL+GraphQLClientEvents")]
    class GraphQLClientEvents: __il::Il2CppObject {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClientEvents,
        }
        fields {
            pub onRequestSucceeded: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>,
            pub onRequestFailed: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>,
        }
        consts {
            kPrefix: &'static str = "[GraphQLClient] ";
        }
        methods {
            inst fn LogError_Exception1(exception: __il::Gc<crate::System::Exception>) = "LogError";
            inst fn LogError_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogError";
            inst fn LogInfo_Exception1(exception: __il::Gc<crate::System::Exception>) = "LogInfo";
            inst fn LogInfo_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogInfo";
            inst fn LogVerbose(message: __il::Gc<__il::Il2CppString>);
            inst fn LogWarning(message: __il::Gc<__il::Il2CppString>);
            ctor fn New(onRequestSucceeded: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>, onRequestFailed: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn OnRequestFailed(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            inst fn OnRequestSucceeded(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            inst fn _ctor(onRequestSucceeded: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>, onRequestFailed: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>) = ".ctor";
            inst fn add_onRequestFailed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn add_onRequestSucceeded(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn remove_onRequestFailed(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
            inst fn remove_onRequestSucceeded(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>);
        }
    }
}
