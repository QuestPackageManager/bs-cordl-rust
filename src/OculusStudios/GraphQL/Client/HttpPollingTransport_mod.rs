use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+HttpPollingTransport")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "HttpPollingTransport", feature = "OculusStudios+GraphQL+Client+HttpPollingTransport")]
    class HttpPollingTransport: __il::Il2CppObject {
        implements {
            crate::OculusStudios::GraphQL::Client::IGraphQLClientTransport,
            crate::System::IDisposable,
        }
        fields {
            pub _Endpoint_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _AccessToken_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _customAppHeaders: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub _httpTransport: __il::Gc<crate::OculusStudios::GraphQL::Client::HttpTransport>,
        }
        methods {
            inst fn Dispose();
            inst fn ExecuteAsync(graphQLRequest: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequest>, executor: __il::Gc<crate::OculusStudios::GraphQL::Client::MinimalMainThreadExecutor>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponseStream>>>;
            inst fn GetHttpTransport(endpoint: __il::Gc<__il::Il2CppString>, accessToken: __il::Gc<__il::Il2CppString>, customAppHeaders: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::OculusStudios::GraphQL::Client::HttpTransport>;
            ctor fn New();
            inst fn StartHttpPollingAsync(liveQuery: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLLiveQuery>, operation: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponseStream>, executor: __il::Gc<crate::OculusStudios::GraphQL::Client::MinimalMainThreadExecutor>);
            inst fn _ctor() = ".ctor";
            inst fn get_AccessToken() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CustomAppHeaders() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn get_Endpoint() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AccessToken(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CustomAppHeaders(value: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn set_Endpoint(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
