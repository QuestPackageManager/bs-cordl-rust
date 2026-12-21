use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+AssetFile")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "AssetFile", feature = "Oculus+Platform+AssetFile")]
    class AssetFile: __il::Il2CppObject {
        methods {
            static fn Delete(assetFileID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDeleteResult>>>;
            static fn DeleteById(assetFileID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDeleteResult>>>;
            static fn DeleteByName(assetFileName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDeleteResult>>>;
            static fn Download(assetFileID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadResult>>>;
            static fn DownloadById(assetFileID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadResult>>>;
            static fn DownloadByName(assetFileName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadResult>>>;
            static fn DownloadCancel(assetFileID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadCancelResult>>>;
            static fn DownloadCancelById(assetFileID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadCancelResult>>>;
            static fn DownloadCancelByName(assetFileName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadCancelResult>>>;
            static fn GetList() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetDetailsList>>>;
            static fn SetDownloadUpdateNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<crate::Oculus::Platform::Models::AssetFileDownloadUpdate>>>);
            static fn Status(assetFileID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetDetails>>>;
            static fn StatusById(assetFileID: u64) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetDetails>>>;
            static fn StatusByName(assetFileName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AssetDetails>>>;
        }
    }
}
