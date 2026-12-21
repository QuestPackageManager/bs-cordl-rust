use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+ConstantHelper")]
cordl_type! {
    #[il2cpp("System.Numerics", "ConstantHelper", feature = "System+Numerics+ConstantHelper")]
    class ConstantHelper: __il::Il2CppObject {
        methods {
            static fn GetByteWithAllBitsSet() -> u8;
            static fn GetDoubleWithAllBitsSet() -> f64;
            static fn GetInt16WithAllBitsSet() -> i16;
            static fn GetInt32WithAllBitsSet() -> i32;
            static fn GetInt64WithAllBitsSet() -> i64;
            static fn GetSByteWithAllBitsSet() -> i8;
            static fn GetSingleWithAllBitsSet() -> f32;
            static fn GetUInt16WithAllBitsSet() -> u16;
            static fn GetUInt32WithAllBitsSet() -> u32;
            static fn GetUInt64WithAllBitsSet() -> u64;
        }
    }
}
