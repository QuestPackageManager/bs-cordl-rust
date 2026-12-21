use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GraphAPIClient")]
cordl_type! {
    #[il2cpp("", "GraphAPIClient", feature = "GraphAPIClient")]
    class GraphAPIClient: __il::Il2CppObject {
        fields {
            pub _graphUrl: __il::Gc<__il::Il2CppString>,
            pub _graphAccessToken: __il::Gc<__il::Il2CppString>,
            pub _client: __il::Gc<crate::System::Net::Http::HttpClient>,
            pub _configureRequestHeaders: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>>>,
        }
        types {
            #[cfg(feature = "GraphAPIClient+PostOptions")]
            pub PostOptions = crate::GlobalNamespace::GraphAPIClient_PostOptions;
        }
        methods {
            static fn CalculateDelayMsBeforeRetry(numAttempts: i32, postOptions: crate::GlobalNamespace::GraphAPIClient_PostOptions) -> i32;
            ctor fn New(graphUrl: __il::Gc<__il::Il2CppString>, graphAccessToken: __il::Gc<__il::Il2CppString>, configureRequestHeaders: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>>>);
            inst fn PostLoggedOut<TRequest, TResponse>(path: __il::Gc<__il::Il2CppString>, request: TRequest, postOptions: crate::GlobalNamespace::GraphAPIClient_PostOptions, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResponse>>;
            inst fn Post_Il2CppString_TRequest_GraphAPIClient_PostOptions_CancellationToken0<TRequest, TResponse>(path: __il::Gc<__il::Il2CppString>, accessToken: __il::Gc<__il::Il2CppString>, request: TRequest, postOptions: crate::GlobalNamespace::GraphAPIClient_PostOptions, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResponse>> = "Post";
            inst fn Post_Uri_HttpContent_CancellationToken1<TResponse>(uri: __il::Gc<crate::System::Uri>, accessToken: __il::Gc<__il::Il2CppString>, httpContent: __il::Gc<crate::System::Net::Http::HttpContent>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TResponse>> = "Post";
            inst fn _ctor(graphUrl: __il::Gc<__il::Il2CppString>, graphAccessToken: __il::Gc<__il::Il2CppString>, configureRequestHeaders: __il::Gc<crate::System::Action_1<__il::Gc<crate::System::Net::Http::Headers::HttpRequestHeaders>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_GraphAPIClient+PostOptions")]
cordl_type! {
    #[il2cpp("", "GraphAPIClient/PostOptions", feature = "GraphAPIClient+PostOptions")]
    struct GraphAPIClient_PostOptions {
        fields {
            pub MaxRetries: i32,
            pub MinWaitTimeForRetryMs: i32,
            pub WithExponentialBackoff: bool,
        }
    }
}
