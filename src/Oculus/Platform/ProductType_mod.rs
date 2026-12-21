use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+ProductType")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "ProductType")]
    enum ProductType: i32 {
        CONSUMABLE = 2i32,
        DURABLE = 1i32,
        SUBSCRIPTION = 3i32,
        Unknown = 0i32,
    }
}
