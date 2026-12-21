use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAbuseReportRecording")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAbuseReportRecording", feature = "Oculus+Platform+MessageWithAbuseReportRecording")]
    class MessageWithAbuseReportRecording: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AbuseReportRecording>> {
        methods {
            virtual(7) fn GetAbuseReportRecording() -> __il::Gc<crate::Oculus::Platform::Models::AbuseReportRecording>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AbuseReportRecording>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
