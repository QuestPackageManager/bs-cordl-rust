use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+ClientExtensions")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "ClientExtensions", feature = "OculusStudios+GraphQL+Client+ClientExtensions")]
    class ClientExtensions: __il::Il2CppObject {
        methods {
            static fn CreateGraphQLRequestExceptionFromError(error: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLError>) -> __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequestException>;
            static fn ExtractDataStringFromResponse(response: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponse>) -> __il::Gc<__il::Il2CppString>;
            static fn ProcessModel_Il2CppString0<T>(dataString: __il::Gc<__il::Il2CppString>) -> T = "ProcessModel";
            static fn ProcessModel_Type1(dataString: __il::Gc<__il::Il2CppString>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "ProcessModel";
        }
    }
}
