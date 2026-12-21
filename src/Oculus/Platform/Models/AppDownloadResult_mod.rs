use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AppDownloadResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AppDownloadResult", feature = "Oculus+Platform+Models+AppDownloadResult")]
    class AppDownloadResult: __il::Il2CppObject {
        fields {
            pub AppInstallResult: crate::Oculus::Platform::AppInstallResult,
            pub Timestamp: i64,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
