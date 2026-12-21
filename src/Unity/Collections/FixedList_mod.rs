use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedList")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedList", feature = "Unity+Collections+FixedList")]
    struct FixedList, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn Capacity<BUFFER, T>() -> i32;
            static fn CheckResize<BUFFER, T>(newLength: i32);
            static fn PaddingBytes<T>() -> i32;
            static fn StorageBytes<BUFFER, T>() -> i32;
        }
    }
}
