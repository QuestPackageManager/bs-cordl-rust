use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Web+REST")]
cordl_type! {
    #[il2cpp("OSCE.Web", "REST", feature = "OSCE+Web+REST")]
    class REST: __il::Il2CppObject {
        fields {
            pub _handler: __il::Gc<crate::System::Net::Http::HttpClientHandler>,
            pub _timer: __il::Gc<crate::System::Diagnostics::Stopwatch>,
            pub _lock: __il::Gc<__il::Il2CppObject>,
        }
        consts {
            EXPIRE_SECONDS: i32 = 120i32;
        }
        methods {
            static fn BuildQueryString(query: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>, isFirstParameter: bool) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            inst fn BuildUri(path: __il::Gc<__il::Il2CppString>, auth: __il::Gc<__il::Il2CppString>, query: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::System::Uri>>>;
            inst fn CreateClient(metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>) -> __il::Gc<crate::System::Net::Http::HttpClient>;
            inst fn GetHandler() -> __il::Gc<crate::System::Net::Http::HttpClientHandler>;
            ctor fn New();
            inst fn PostAsync(path: __il::Gc<__il::Il2CppString>, auth: __il::Gc<__il::Il2CppString>, json: __il::Gc<__il::Il2CppString>, batchToSend: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>, onSucceed: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>>>, onFail: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Exception>, crate::OSCE::Web::FailedPostRequest>>, cancel: crate::System::Threading::CancellationToken, attempts: i32, queryParams: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>, metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppString>>>;
            static fn PostRequest(path: __il::Gc<__il::Il2CppString>, authToken: __il::Gc<__il::Il2CppString>, json: __il::Gc<__il::Il2CppString>, batchToSend: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>, onSucceed: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>>>, onFail: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Exception>, crate::OSCE::Web::FailedPostRequest>>, attempts: i32, queryParams: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>, metaApiUserAgentProvider: __il::Gc<crate::OculusStudios::MetaNetworking::Utils::IMetaApiUserAgentProvider>);
            inst fn _ctor() = ".ctor";
        }
    }
}
