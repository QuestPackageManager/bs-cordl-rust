use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+Models+AppDownloadProgressResult")]
cordl_type! {
    #[il2cpp("Oculus.Platform.Models", "AppDownloadProgressResult", feature = "Oculus+Platform+Models+AppDownloadProgressResult")]
    class AppDownloadProgressResult: __il::Il2CppObject {
        fields {
            pub DownloadBytes: i64,
            pub DownloadedBytes: i64,
            pub StatusCode: crate::Oculus::Platform::AppStatus,
        }
        methods {
            ctor fn New(o: crate::System::IntPtr);
            inst fn _ctor(o: crate::System::IntPtr) = ".ctor";
        }
    }
}
