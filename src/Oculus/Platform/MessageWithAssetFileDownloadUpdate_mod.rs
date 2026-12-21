use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+MessageWithAssetFileDownloadUpdate")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "MessageWithAssetFileDownloadUpdate", feature = "Oculus+Platform+MessageWithAssetFileDownloadUpdate")]
    class MessageWithAssetFileDownloadUpdate: crate::Oculus::Platform::Message_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadUpdate>> {
        methods {
            virtual(20) fn GetAssetFileDownloadUpdate() -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadUpdate>;
            virtual(74) fn GetDataFromMessage(c_message: crate::System::IntPtr) -> __il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadUpdate>;
            ctor fn New(c_message: crate::System::IntPtr);
            inst fn _ctor(c_message: crate::System::IntPtr) = ".ctor";
        }
    }
}
