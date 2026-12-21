use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAppDownloadProgressResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAppDownloadProgressResult", feature = "Oculus+Platform+MessageWithAppDownloadProgressResult")]
    class MessageWithAppDownloadProgressResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AppDownloadProgressResult>> {
        methods {
            virtual(11) fn GetAppDownloadProgressResult() -> __il::Gc<crate::Oculus::Platform::Models::AppDownloadProgressResult>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AppDownloadProgressResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
