use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeModificationFlags")]
cordl_type! {
    #[il2cpp("", "CompositeModificationFlags")]
    enum CompositeModificationFlags: i32 {
        RotationX = 2i32,
        RotationY = 4i32,
        RotationZ = 8i32,
        TranslationX = 16i32,
        TranslationY = 32i32,
        TranslationZ = 64i32,
    }
}
