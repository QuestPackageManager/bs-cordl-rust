use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+Client+GraphQLClient")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.Client", "GraphQLClient", feature = "OculusStudios+GraphQL+Client+GraphQLClient")]
    class GraphQLClient: __il::Il2CppObject {
        implements {
            crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClient,
        }
        fields {
            pub requestResponseTransport: __il::Gc<crate::OculusStudios::GraphQL::Client::IGraphQLClientTransport>,
            pub externalEvents: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClientEvents>,
            pub initialized: bool,
            pub requestQueuePaused: bool,
            pub applicationSuspended: bool,
            pub applicationOnline: bool,
            pub pendingRequestId: i64,
            pub asyncAccessViolations: i64,
            pub _minRequestTimeoutMs: i32,
            pub gameActiveTask: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<__il::Gc<__il::Il2CppObject>>>,
            pub mainThreadExecutor: __il::Gc<crate::OculusStudios::GraphQL::Client::MinimalMainThreadExecutor>,
            pub requestQueue: __il::Gc<crate::System::Collections::Concurrent::ConcurrentQueue_1<i64>>,
            pub pendingRequests: __il::Gc<crate::System::Collections::Concurrent::ConcurrentDictionary_2<i64, __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>>>,
            pub inProgressRequests: __il::Gc<crate::System::Collections::Generic::HashSet_1<i64>>,
            pub _endpoint: __il::Gc<__il::Il2CppString>,
        }
        consts {
            AccessViolationRetryDelayMs: i32 = 100i32;
            MaxTriesForUserInitiatedRetryAccessViolation: i32 = 100i32;
            RequestIdPadLeft: i32 = 3i32;
            RequestQueuePausedRetryDelayMs: i32 = 1500i32;
            TimeToWaitBeforeRetryProcessMs: i32 = 1000i32;
        }
        methods {
            inst fn CleanupRequest(requestId: i64, request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>);
            inst fn CleanupRequestAsync(requestId: i64, request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ErrorOutMutation<T>(request: __il::Gc<crate::OculusStudios::GraphQL::Client::MutationRequest>, e: __il::Gc<crate::System::Exception>);
            inst fn ExecuteAsync(request: __il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::OculusStudios::GraphQL::Client::GraphQLResponseStream>>>;
            inst fn GetEffectiveTimeoutMs(requestTimeoutMs: i32) -> i32;
            inst fn InternalMutateData<T>(request: __il::Gc<crate::OculusStudios::GraphQL::Client::MutationRequest>);
            inst fn InternalQueryData<TBackend>(request: __il::Gc<crate::OculusStudios::GraphQL::Client::QueryRequest>);
            inst fn LogRequestState(requestId: i64, requestState: crate::OculusStudios::GraphQL::ClientInterface::RequestState);
            inst fn Mutate_IMutationRequest0<TBackend>(requestBase: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IMutationRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TBackend>> = "Mutate";
            inst fn Mutate_IMutationRequest1<TBackend, TFrontend>(requestBase: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IMutationRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TFrontend>> = "Mutate";
            ctor fn New(minRequestTimeoutMs: i32);
            inst fn OculusStudios_GraphQL_ClientInterface_IGraphQLClient_Initialize(endpoint: __il::Gc<__il::Il2CppString>, accessToken: __il::Gc<__il::Il2CppString>, customAppHeaders: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>, logger: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLClientEvents>) = "OculusStudios.GraphQL.ClientInterface.IGraphQLClient.Initialize";
            inst fn OculusStudios_GraphQL_ClientInterface_IGraphQLClient_SetCustomAppHeaders(customAppHeaders: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) = "OculusStudios.GraphQL.ClientInterface.IGraphQLClient.SetCustomAppHeaders";
            inst fn OnApplicationResumed();
            inst fn OnApplicationSuspended();
            inst fn PauseRequestQueue();
            inst fn ProcessRequest(requestId: i64) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn Query_IQueryRequest0<TBackend>(requestBase: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IQueryRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TBackend>> = "Query";
            inst fn Query_IQueryRequest1<TBackend, TFrontend>(requestBase: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IQueryRequest>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<TFrontend>> = "Query";
            inst fn ResetRequestForUserInitiatedRetryAsync(request: __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn ResumeRequestQueue();
            inst fn RetryOrErrorOutMutationAsync<T>(request: __il::Gc<crate::OculusStudios::GraphQL::Client::MutationRequest>, e: __il::Gc<crate::System::Exception>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SetApplicationOffline();
            inst fn SetApplicationOnline();
            inst fn SetMinRequestTimeoutMs(minRequestTimeoutMs: i32);
            inst fn Update(deltaTime: f32);
            inst fn WaitUntilRequestQueueIsResumed(cancellationToken: crate::System::Threading::CancellationToken, operationType: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor(minRequestTimeoutMs: i32) = ".ctor";
            static fn add_onRequestCreated(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>, __il::Gc<__il::Il2CppString>>>);
            static fn remove_onRequestCreated(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
