use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Web+DefaultRequestSender")]
cordl_type! {
    #[il2cpp("OSCE.Web", "DefaultRequestSender", feature = "OSCE+Web+DefaultRequestSender")]
    class DefaultRequestSender: __il::Il2CppObject {
        implements {
            crate::OSCE::Web::IRequestSender,
        }
        fields {
            pub _instance: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>,
        }
        methods {
            ctor fn New(instance: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>);
            inst fn SendBatchRequest(oculusGraphURL: __il::Gc<__il::Il2CppString>, endpoint: __il::Gc<__il::Il2CppString>, batch: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>, onSucceed: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>>>, onFail: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Exception>, crate::OSCE::Web::FailedPostRequest>>);
            inst fn SendIdRequest(oculusGraphURL: __il::Gc<__il::Il2CppString>, endpoint: __il::Gc<__il::Il2CppString>, idRequest: crate::OSCE::Analytics::GetIdParams, onSucceed: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>>>, onFail: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Exception>, crate::OSCE::Web::FailedPostRequest>>);
            inst fn _ctor(instance: __il::Gc<crate::OSCE::Analytics::AnalyticsManager>) = ".ctor";
        }
    }
}
