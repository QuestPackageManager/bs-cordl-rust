use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+BitField32")]
cordl_type! {
    #[il2cpp("Unity.Collections", "BitField32", feature = "Unity+Collections+BitField32")]
    struct BitField32 {
        fields {
            pub Value: u32,
        }
        methods {
            static fn CheckArgs(pos: i32, numBits: i32);
            inst fn Clear();
            inst fn CountBits() -> i32;
            inst fn CountLeadingZeros() -> i32;
            inst fn CountTrailingZeros() -> i32;
            inst fn GetBits(pos: i32, numBits: i32) -> u32;
            inst fn IsSet(pos: i32) -> bool;
            inst fn SetBits_i32_1(pos: i32, value: bool, numBits: i32) = "SetBits";
            inst fn SetBits_i32__cordl_bool0(pos: i32, value: bool) = "SetBits";
            inst fn TestAll(pos: i32, numBits: i32) -> bool;
            inst fn TestAny(pos: i32, numBits: i32) -> bool;
            inst fn TestNone(pos: i32, numBits: i32) -> bool;
            inst fn _ctor(initialValue: u32) = ".ctor";
        }
    }
}
