use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedStringUtils")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedStringUtils", feature = "Unity+Collections+FixedStringUtils")]
    class FixedStringUtils: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Collections+FixedStringUtils+UintFloatUnion")]
            pub UintFloatUnion = crate::Unity::Collections::FixedStringUtils_UintFloatUnion;
        }
        methods {
            static fn Base10ToBase2(output: __il::ByRefMut<f32>, mantissa10: u64, exponent10: i32) -> crate::Unity::Collections::ParseError;
            static fn Base2ToBase10(mantissa10: __il::ByRefMut<u64>, exponent10: __il::ByRefMut<i32>, input: f32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+FixedStringUtils+UintFloatUnion")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedStringUtils/UintFloatUnion", feature = "Unity+Collections+FixedStringUtils+UintFloatUnion")]
    struct FixedStringUtils_UintFloatUnion, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<4, u32>,
        }
        accessors {
            safe fn uintValue, set_uintValue: u32 = 0x0;
            safe fn floatValue, set_floatValue: f32 = 0x0;
        }
    }
}
