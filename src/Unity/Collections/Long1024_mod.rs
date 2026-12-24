use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+Long1024")]
cordl_type! {
    #[il2cpp("Unity.Collections", "Long1024", feature = "Unity+Collections+Long1024")]
    struct Long1024 {
        implements {
            crate::Unity::Collections::IIndexable_1<i64>,
        }
        fields {
            pub f0: crate::Unity::Collections::Long512,
            pub f1: crate::Unity::Collections::Long512,
        }
        methods {
            inst fn ElementAt(index: i32) -> i64 as __il::ByRefMut<i64>;
            inst fn get_Length() -> i32;
            inst fn set_Length(value: i32);
        }
    }
}
