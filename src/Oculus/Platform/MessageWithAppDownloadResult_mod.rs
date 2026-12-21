use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAppDownloadResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAppDownloadResult", feature = "Oculus+Platform+MessageWithAppDownloadResult")]
    class MessageWithAppDownloadResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AppDownloadResult>> {
        methods {
            virtual(12) fn GetAppDownloadResult() -> __il::Gc<crate::Oculus::Platform::Models::AppDownloadResult>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AppDownloadResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
