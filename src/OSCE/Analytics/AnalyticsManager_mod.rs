use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Analytics+AnalyticsManager")]
cordl_type! {
    #[il2cpp("OSCE.Analytics", "AnalyticsManager", feature = "OSCE+Analytics+AnalyticsManager")]
    class AnalyticsManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _graphApiBaseUrl: __il::Gc<__il::Il2CppString>,
            pub _activeModeAfterAuth: crate::OSCE::Analytics::AnalyticsSystemModeEnum,
            pub _activeMode: crate::OSCE::Analytics::AnalyticsSystemModeEnum,
            pub _oculusAuthToken: __il::Gc<__il::Il2CppString>,
            pub _platformUserID: __il::Gc<__il::Il2CppString>,
            pub _gameSpecificUserID: __il::Gc<__il::Il2CppString>,
            pub _gameSpecificRID: __il::Gc<__il::Il2CppString>,
            pub _platformRID: __il::Gc<__il::Il2CppString>,
            pub _environment: __il::Gc<__il::Il2CppString>,
            pub _buildIdentifier: __il::Gc<__il::Il2CppString>,
            pub _sessionId: __il::Gc<__il::Il2CppString>,
            pub _defaultLogger: __il::Gc<__il::Il2CppString>,
            pub _secondsBetweenSends: i32,
            pub _timeOfNextBatchCheck: i64,
            pub _sessionRequestCount: u32,
            pub _sessionStopwatch: __il::Gc<crate::System::Diagnostics::Stopwatch>,
            pub _queuedIdRequests: __il::Gc<crate::System::Collections::Generic::Queue_1<crate::OSCE::Analytics::GetIdParams>>,
            pub _nextIdRetrievalTimestamp: i64,
            pub _idRetrievalActive: bool,
            pub _failedIdRetrievalCount: i32,
            pub _requestSender: __il::Gc<crate::OSCE::Web::IRequestSender>,
            pub _metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>,
            pub _unsentEvents: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::OSCE::Analytics::BaseAnalyticsEvent>>>,
            pub _analyticsBatchingThread: __il::Gc<crate::OSCE::Analytics::AnalyticsBatchingThread>,
        }
        consts {
            FAILED_RID_RETRIEVE_RETRY_SECONDS: i32 = 5i32;
            GraphAPIProdUrl: &'static str = "https://graph.oculus.com";
            MAX_FAILED_RID_RETRIEVE_RETRY_SECONDS: i32 = 60i32;
            MAX_QUEUE_SIZE: i32 = 30i32;
        }
        methods {
            inst fn CheckIfIDPresent(analyticsEvent: __il::Gc<crate::OSCE::Analytics::BaseAnalyticsEvent>, hasPlatformRID: bool, hasSpecificRID: bool, hasPlatformID: bool, hasGameSpecificID: bool) -> bool;
            inst fn CheckToQueueEvents();
            inst fn CheckToSendNextBatch();
            inst fn CreateNewSessionId();
            inst fn Deinitialize();
            inst fn FixedUpdate();
            inst fn FlushAllEvents();
            inst fn GetActiveMode() -> crate::OSCE::Analytics::AnalyticsSystemModeEnum;
            inst fn GetDefaultLogger() -> __il::Gc<__il::Il2CppString>;
            inst fn GetGameSpecificID() -> __il::Gc<__il::Il2CppString>;
            inst fn GetGameSpecificRID() -> __il::Gc<__il::Il2CppString>;
            inst fn GetGraphAPIUrl() -> __il::Gc<__il::Il2CppString>;
            inst fn GetPlatformRID() -> __il::Gc<__il::Il2CppString>;
            inst fn GetPlatformUserID() -> __il::Gc<__il::Il2CppString>;
            inst fn GetSessionId() -> __il::Gc<__il::Il2CppString>;
            inst fn GetSessionOrder() -> u32;
            inst fn GetSessionTimeMS() -> i64;
            inst fn IncrementSessionOrder();
            inst fn InitializeAnalytics(oculusAuthToken: __il::Gc<__il::Il2CppString>, defaultLogger: __il::Gc<__il::Il2CppString>, secondsBetweenSends: i32, startingMode: crate::OSCE::Analytics::AnalyticsSystemModeEnum, requestSender: __il::Gc<crate::OSCE::Web::IRequestSender>, environment: __il::Gc<__il::Il2CppString>, buildIdentifier: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OnAnalyticsIDRetrieveSuccess(result: __il::Gc<__il::Il2CppString>, _cordl__: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>);
            inst fn OnAnalyticsIdRetrieveFailed(e: __il::Gc<crate::System::Exception>, failedRequest: crate::OSCE::Web::FailedPostRequest);
            inst fn OnApplicationQuit();
            inst fn OnBatchFailed(e: __il::Gc<crate::System::Exception>, request: crate::OSCE::Web::FailedPostRequest);
            inst fn OnBatchSuccess(result: __il::Gc<__il::Il2CppString>, batch: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>);
            inst fn QueueIdRequest(isResettingId: bool);
            inst fn ResetAnalyticsId();
            inst fn SendAnalyticsEvent<T>(newEvent: T, isThreaded: bool, timestampToApply: i32);
            inst fn SendBatch(batch: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>);
            inst fn SendIdRequest();
            inst fn SendMultipleEventsWithSameTimestamp<T>(newEvents: __il::Gc<crate::System::Collections::Generic::List_1<T>>, isThreaded: bool);
            inst fn SetGraphApiBaseUrl(graphApiBaseUrl: __il::Gc<__il::Il2CppString>);
            inst fn SetMetaApiUserAgentProvider(metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>);
            inst fn SetOculusAuthToken(oculusAuthToken: __il::Gc<__il::Il2CppString>);
            inst fn SetSystemMode(newMode: crate::OSCE::Analytics::AnalyticsSystemModeEnum);
            inst fn Shutdown();
            inst fn TryGetNextBatch(nextBatch: __il::ByRefMut<__il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>>) -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_BuildID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Environment() -> __il::Gc<__il::Il2CppString>;
            inst fn get_GameSpecificRID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_GameSpecificUserID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_OculusAuthToken() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PlatformRID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_PlatformUserID() -> __il::Gc<__il::Il2CppString>;
            inst fn get_metaApiUserAgentProvider() -> __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>;
        }
    }
}
