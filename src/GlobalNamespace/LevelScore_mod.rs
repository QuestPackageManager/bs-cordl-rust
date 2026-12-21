use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelScore")]
cordl_type! {
    #[il2cpp("", "LevelScore", feature = "LevelScore")]
    struct LevelScore {
        fields {
            pub multiplied: i32,
            pub modified: i32,
            pub maxMultiplied: i32,
            pub maxModified: i32,
        }
        methods {
            inst fn _ctor(multiplied: i32, modified: i32, maxMultiplied: i32, maxModified: i32) = ".ctor";
        }
    }
}
