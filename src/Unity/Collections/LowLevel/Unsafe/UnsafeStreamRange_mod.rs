use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeStreamRange")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeStreamRange", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeStreamRange")]
    struct UnsafeStreamRange {
        fields {
            pub Block: __il::Gc<__il::Il2CppObject>,
            pub OffsetInFirstBlock: i32,
            pub ElementCount: i32,
            pub LastOffset: i32,
            pub NumberOfBlocks: i32,
        }
    }
}
