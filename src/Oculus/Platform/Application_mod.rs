use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Application")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "Application", feature = "Oculus+Platform+Application")]
    class Application: __il::Il2CppObject {
        methods {
            static fn CancelAppDownload() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AppDownloadResult>>>;
            static fn CheckAppDownloadProgress() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AppDownloadProgressResult>>>;
            static fn GetVersion() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::ApplicationVersion>>>;
            static fn InstallAppUpdateAndRelaunch(deeplink_options: __il::Gc<crate::Oculus::Platform::ApplicationOptions>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AppDownloadResult>>>;
            static fn LaunchOtherApp(appID: u64, deeplink_options: __il::Gc<crate::Oculus::Platform::ApplicationOptions>) -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<__il::Il2CppString>>>;
            static fn StartAppDownload() -> __il::Gc<crate::Oculus::Platform::Request_1<__il::Gc<crate::Oculus::Platform::Models::AppDownloadResult>>>;
        }
    }
}
