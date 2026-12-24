use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+IGraphQLClientEvents")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "IGraphQLClientEvents", feature = "OculusStudios+GraphQL+ClientInterface+IGraphQLClientEvents")]
    interface IGraphQLClientEvents, contract = IGraphQLClientEvents_Methods {
        methods {
            virtual(5) fn LogError_Exception1(exception: __il::Gc<crate::System::Exception>) = "LogError";
            virtual(4) fn LogError_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogError";
            virtual(2) fn LogInfo_Exception1(exception: __il::Gc<crate::System::Exception>) = "LogInfo";
            virtual(1) fn LogInfo_Il2CppString0(message: __il::Gc<__il::Il2CppString>) = "LogInfo";
            virtual(0) fn LogVerbose(message: __il::Gc<__il::Il2CppString>);
            virtual(3) fn LogWarning(message: __il::Gc<__il::Il2CppString>);
            virtual(7) fn OnRequestFailed(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            virtual(6) fn OnRequestSucceeded(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
        }
    }
}
