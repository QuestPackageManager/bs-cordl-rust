use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAssetFileDownloadCancelResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAssetFileDownloadCancelResult", feature = "Oculus+Platform+MessageWithAssetFileDownloadCancelResult")]
    class MessageWithAssetFileDownloadCancelResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadCancelResult>> {
        methods {
            virtual(18) fn GetAssetFileDownloadCancelResult() -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadCancelResult>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadCancelResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
