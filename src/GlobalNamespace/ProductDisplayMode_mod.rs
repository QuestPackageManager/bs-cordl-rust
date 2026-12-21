use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ProductDisplayMode")]
cordl_type! {
    #[il2cpp("", "ProductDisplayMode")]
    enum ProductDisplayMode: i32 {
        Always = 0i32,
        WhenOwned = 1i32,
    }
}
