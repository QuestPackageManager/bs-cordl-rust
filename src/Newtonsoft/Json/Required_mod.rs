use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Required")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "Required")]
    enum Required: i32 {
        AllowNull = 1i32,
        Always = 2i32,
        Default = 0i32,
        DisallowNull = 3i32,
    }
}
