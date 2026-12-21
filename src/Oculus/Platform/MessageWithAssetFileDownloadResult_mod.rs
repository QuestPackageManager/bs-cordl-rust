use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAssetFileDownloadResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAssetFileDownloadResult", feature = "Oculus+Platform+MessageWithAssetFileDownloadResult")]
    class MessageWithAssetFileDownloadResult: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadResult>> {
        methods {
            virtual(19) fn GetAssetFileDownloadResult() -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadResult>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadResult>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
