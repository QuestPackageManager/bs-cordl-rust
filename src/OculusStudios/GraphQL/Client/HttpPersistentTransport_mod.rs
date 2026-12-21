use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+HttpPersistentTransport")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "HttpPersistentTransport", feature = "OculusStudios+GraphQL+Client+HttpPersistentTransport")]
    class HttpPersistentTransport: __il::Il2CppObject {
        implements {
            crate::OculusStudios::GraphQL::Client::IGraphQLClientTransport,
            crate::System::IDisposable,
        }
        fields {
            pub _Endpoint_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _AccessToken_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _customAppHeaders: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub logger: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClientEvents>,
            pub http_: __il::Gc<crate::OculusStudios::GraphQL::Client::HttpRequestManager>,
        }
        consts {
            BUFF_SIZE: i32 = 1024i32;
        }
        methods {
            inst fn Dispose();
            inst fn ExecuteAsync(graphQLRequest: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequest>, MinimalMainThreadExecutor: __il::Gc<crate::OculusStudios::GraphQL::Client::MinimalMainThreadExecutor>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponseStream>>>;
            inst fn GetHttpRequest(graphQLRequest: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequest>) -> __il::Gc<crate::System::Net::Http::HttpRequestMessage>;
            ctor fn New(logger: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClientEvents>);
            inst fn ReadFromStream(liveQuery: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLLiveQuery>, responseStream: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponseStream>, MinimalMainThreadExecutor: __il::Gc<crate::OculusStudios::GraphQL::Client::MinimalMainThreadExecutor>);
            inst fn _ctor(logger: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClientEvents>) = ".ctor";
            inst fn get_AccessToken() -> __il::Gc<__il::Il2CppString>;
            inst fn get_CustomAppHeaders() -> __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            inst fn get_Endpoint() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AccessToken(value: __il::Gc<__il::Il2CppString>);
            inst fn set_CustomAppHeaders(value: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>);
            inst fn set_Endpoint(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
