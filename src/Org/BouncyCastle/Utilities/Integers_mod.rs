use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Utilities+Integers")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Utilities", "Integers", feature = "Org+BouncyCastle+Utilities+Integers")]
    class Integers: __il::Il2CppObject, contract = Integers_Methods {
        methods {
            ctor fn New();
            static fn NumberOfLeadingZeros(i: i32) -> i32;
            static fn NumberOfTrailingZeros(i: i32) -> i32;
            static fn RotateLeft_i32_0(i: i32, distance: i32) -> i32 = "RotateLeft";
            static fn RotateLeft_u32_1(i: u32, distance: i32) -> u32 = "RotateLeft";
            static fn RotateRight_i32_0(i: i32, distance: i32) -> i32 = "RotateRight";
            static fn RotateRight_u32_1(i: u32, distance: i32) -> u32 = "RotateRight";
            inst fn _ctor() = ".ctor";
        }
    }
}
