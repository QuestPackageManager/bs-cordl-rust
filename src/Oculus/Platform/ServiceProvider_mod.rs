use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+ServiceProvider")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "ServiceProvider")]
    enum ServiceProvider: i32 {
        Dropbox = 1i32,
        Facebook = 2i32,
        Google = 3i32,
        Instagram = 4i32,
        RemoteMedia = 5i32,
        Unknown = 0i32,
    }
}
