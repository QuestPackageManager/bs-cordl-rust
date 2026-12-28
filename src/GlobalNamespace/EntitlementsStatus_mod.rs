use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EntitlementsStatus")]
cordl_type! {
    #[il2cpp("", "EntitlementsStatus")]
    enum EntitlementsStatus: i32 {
        Unknown = 0i32,
        NotOwned = 1i32,
        NotDownloaded = 2i32,
        _cordl_Ok = 3i32 => "Ok",
    }
}
