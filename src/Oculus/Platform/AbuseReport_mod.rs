use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+AbuseReport")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "AbuseReport", feature = "Oculus+Platform+AbuseReport")]
    class AbuseReport: __il::Il2CppObject {
        methods {
            static fn ReportRequestHandled(response: crate::Oculus::Platform::ReportRequestResponse) -> __il::Gc<crate::Oculus::Platform::Request>;
            static fn SetReportButtonPressedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
