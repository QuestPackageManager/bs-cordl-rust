use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+TypeGenerationOptions")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeGenerationOptions")]
    enum TypeGenerationOptions: i32 {
        Default = 6i32,
        None = 0i32,
        ReferenceType = 4i32,
        ValueType = 2i32,
    }
}
