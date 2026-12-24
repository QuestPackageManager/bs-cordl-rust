use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OSCE+Web+IRequestSender")]
cordl_type! {
    #[il2cpp("OSCE.Web", "IRequestSender", feature = "OSCE+Web+IRequestSender")]
    interface IRequestSender, contract = IRequestSender_Methods {
        methods {
            virtual(0) fn SendBatchRequest(oculusGraphURL: __il::Gc<__il::Il2CppString>, endpoint: __il::Gc<__il::Il2CppString>, batch: __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>, onSucceed: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>>>, onFail: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Exception>, crate::OSCE::Web::FailedPostRequest>>);
            virtual(1) fn SendIdRequest(oculusGraphURL: __il::Gc<__il::Il2CppString>, endpoint: __il::Gc<__il::Il2CppString>, idRequest: crate::OSCE::Analytics::GetIdParams, onSucceed: __il::Gc<crate::System::Action_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::OSCE::Analytics::LoggerAnalyticsBatch>>>, onFail: __il::Gc<crate::System::Action_2<__il::Gc<crate::System::Exception>, crate::OSCE::Web::FailedPostRequest>>);
        }
    }
}
