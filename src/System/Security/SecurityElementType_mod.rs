use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+SecurityElementType")]
cordl_type! {
    #[il2cpp("System.Security", "SecurityElementType")]
    enum SecurityElementType: i32 {
        Comment = 2i32,
        Format = 1i32,
        Regular = 0i32,
    }
}
