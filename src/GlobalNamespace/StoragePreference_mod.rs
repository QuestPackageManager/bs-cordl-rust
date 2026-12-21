use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StoragePreference")]
cordl_type! {
    #[il2cpp("", "StoragePreference")]
    enum StoragePreference: i32 {
        Cloud = 0i32,
        Local = 1i32,
    }
}
