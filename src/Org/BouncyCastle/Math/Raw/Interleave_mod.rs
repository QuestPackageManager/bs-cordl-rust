use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Raw+Interleave")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Raw", "Interleave", feature = "Org+BouncyCastle+Math+Raw+Interleave")]
    class Interleave: __il::Il2CppObject, contract = Interleave_Methods {
        consts {
            M32: u64 = 1431655765u64;
            M64: u64 = 6148914691236517205u64;
            M64R: u64 = 12297829382473034410u64;
        }
        methods {
            static fn Expand16to32(x: u32) -> u32;
            static fn Expand32to64(x: u32) -> u64;
            static fn Expand64To128(x: u64, z: __il::Gc<__il::Il2CppArray<u64>>, zOff: i32);
            static fn Expand64To128Rev(x: u64, z: __il::Gc<__il::Il2CppArray<u64>>, zOff: i32);
            static fn Expand8to16(x: u32) -> u32;
            ctor fn New();
            static fn Shuffle2(x: u32) -> u32;
            static fn Shuffle_u32_0(x: u32) -> u32 = "Shuffle";
            static fn Shuffle_u64_1(x: u64) -> u64 = "Shuffle";
            static fn Unshuffle2(x: u32) -> u32;
            static fn Unshuffle_u32_0(x: u32) -> u32 = "Unshuffle";
            static fn Unshuffle_u64_1(x: u64) -> u64 = "Unshuffle";
            inst fn _ctor() = ".ctor";
        }
    }
}
