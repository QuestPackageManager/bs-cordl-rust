use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Main+Leaderboards+GraphQLClientLogger")]
cordl_type! {
    #[il2cpp("BeatSaber.Main.Leaderboards", "GraphQLClientLogger", feature = "BeatSaber+Main+Leaderboards+GraphQLClientLogger")]
    class GraphQLClientLogger: __il::Il2CppObject {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClientEvents,
        }
        consts {
            PREFIX: &'static str = "[GraphQLClient]";
        }
        methods {
            inst fn LogError_Exception1(exception: __il::Gc<crate::System::Exception>) = "LogError";
            inst fn LogError_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogError";
            inst fn LogInfo_Exception1(exception: __il::Gc<crate::System::Exception>) = "LogInfo";
            inst fn LogInfo_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogInfo";
            inst fn LogVerbose(message: __il::Gc<__il::Il2CppString>);
            inst fn LogWarning(message: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OnRequestFailed(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            inst fn OnRequestSucceeded(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            inst fn _ctor() = ".ctor";
        }
    }
}
