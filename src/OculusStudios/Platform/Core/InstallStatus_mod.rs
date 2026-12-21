use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OculusStudios+Platform+Core+InstallStatus")]
cordl_type! {
    #[il2cpp("OculusStudios.Platform.Core", "InstallStatus")]
    enum InstallStatus: i32 {
        Downloading = 1i32,
        Installed = 2i32,
        NotInstalled = 0i32,
    }
}
