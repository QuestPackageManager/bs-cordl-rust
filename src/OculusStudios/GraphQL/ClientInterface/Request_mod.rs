use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+GraphQL+ClientInterface+Request")]
cordl_type! {
    #[il2cpp("OculusStudios.GraphQL.ClientInterface", "Request", feature = "OculusStudios+GraphQL+ClientInterface+Request")]
    class Request: __il::Il2CppObject, contract = Request_Methods {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub onRequestStateUpdated: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>, crate::OculusStudios::GraphQL::ClientInterface::RequestState>>,
            pub forceRequestWhenOffline: bool,
            pub clientMutationId: __il::Gc<__il::Il2CppString>,
            pub requestType: crate::OculusStudios::GraphQL::ClientInterface::RequestType,
            pub taskCompletionSource: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<__il::Gc<__il::Il2CppObject>>>,
            pub _requestId: i64,
            pub _requestState: crate::OculusStudios::GraphQL::ClientInterface::RequestState,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
            pub _attempts: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::AttemptData>>>,
        }
        methods {
            inst fn Cancel();
            abstract(10) fn GetCodeGenInfo() -> __il::Gc<crate::OculusStudios::GraphQL::ClientInterface::IGraphQLOperation>;
            virtual(6) fn GetFailureHandlingMethod() -> crate::OculusStudios::GraphQL::ClientInterface::FailureHandlingMethod;
            virtual(7) fn GetLastException() -> __il::Gc<crate::System::Exception>;
            virtual(5) fn GetTimeoutMs() -> i32;
            ctor fn New(forceRequestWhenOffline: bool, requestType: crate::OculusStudios::GraphQL::ClientInterface::RequestType);
            inst fn OnRequestStateChanged(requestState: crate::OculusStudios::GraphQL::ClientInterface::RequestState);
            abstract(8) fn PerformRequest();
            inst fn RegisterException(e: __il::Gc<crate::System::Exception>);
            inst fn RegisterRawResponseData(json: __il::Gc<__il::Il2CppString>);
            inst fn ResetStateForUserInitiatedRetry();
            inst fn SetRequestId(newRequestId: i64);
            inst fn SetRequestState(requestState: crate::OculusStudios::GraphQL::ClientInterface::RequestState);
            abstract(9) fn SupportsClientMutationId() -> bool;
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(forceRequestWhenOffline: bool, requestType: crate::OculusStudios::GraphQL::ClientInterface::RequestType) = ".ctor";
            inst fn add_onRequestStateUpdated(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>, crate::OculusStudios::GraphQL::ClientInterface::RequestState>>);
            inst fn get_attempts() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::AttemptData>>>;
            inst fn get_attemptsPerformed() -> i32;
            inst fn get_cancellationToken() -> crate::System::Threading::CancellationToken;
            inst fn get_requestId() -> i64;
            inst fn get_requestState() -> crate::OculusStudios::GraphQL::ClientInterface::RequestState;
            inst fn remove_onRequestStateUpdated(value: __il::Gc<crate::System::Action_2<__il::Gc<crate::OculusStudios::GraphQL::ClientInterface::Request>, crate::OculusStudios::GraphQL::ClientInterface::RequestState>>);
        }
    }
}
