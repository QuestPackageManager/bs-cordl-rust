use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+PropertyPathPartKind")]
cordl_type! {
    #[il2cpp("Unity.Properties", "PropertyPathPartKind")]
    enum PropertyPathPartKind: i32 {
        Index = 1i32,
        Key = 2i32,
        Name = 0i32,
    }
}
