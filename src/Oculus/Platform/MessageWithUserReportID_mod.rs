use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithUserReportID")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithUserReportID", feature = "Oculus+Platform+MessageWithUserReportID")]
    class MessageWithUserReportID: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::UserReportID>> {
        methods {
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::UserReportID>;
            virtual(73) fn GetUserReportID() -> __il::Gc<crate::Oculus::Platform::Models::UserReportID>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
