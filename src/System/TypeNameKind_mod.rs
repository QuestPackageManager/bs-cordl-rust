use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+TypeNameKind")]
cordl_type! {
    #[il2cpp("System", "TypeNameKind")]
    enum TypeNameKind: i32 {
        FullName = 3i32,
        Name = 0i32,
        SerializationName = 2i32,
        ToString = 1i32,
    }
}
