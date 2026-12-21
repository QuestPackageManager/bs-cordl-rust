use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+HttpTransport")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "HttpTransport", feature = "OculusStudios+GraphQL+Client+HttpTransport")]
    class HttpTransport: __il::Il2CppObject {
        implements {
            crate::OculusStudios::GraphQL::Client::IGraphQLClientTransport,
            crate::System::IDisposable,
        }
        fields {
            pub _Endpoint_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _AccessToken_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _customAppHeaders: __il::Gc<crate::System::Collections::Generic::IDictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>,
            pub http_: __il::Gc<crate::OculusStudios::GraphQL::Client::HttpRequestManager>,
        }
        methods {
            inst fn Dispose();
            inst fn ExecuteAsync(graphQLRequest: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequest>, _cordl__: __il::Gc<crate::OculusStudios::GraphQL::Client::MinimalMainThreadExecutor>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponseStream>>>;
            inst fn GetFullURL(req: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequest>) -> __il::Gc<crate::System::Uri>;
            inst fn GetHttpRequest(graphQLRequest: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequest>) -> __il::Gc<crate::System::Net::Http::HttpRequestMessage>;
            ctor fn New();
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
