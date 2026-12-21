use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+AppStatus")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "AppStatus")]
    enum AppStatus: i32 {
        DownloadQueued = 2i32,
        Downloading = 3i32,
        Entitled = 1i32,
        InstallQueued = 7i32,
        Installed = 5i32,
        Installing = 4i32,
        Uninstalling = 6i32,
        Unknown = 0i32,
    }
}
