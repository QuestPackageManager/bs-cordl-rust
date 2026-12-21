use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+NumericsHelpers")]
cordl_type! {
    #[il2cpp("System.Numerics", "NumericsHelpers", feature = "System+Numerics+NumericsHelpers")]
    class NumericsHelpers: __il::Il2CppObject {
        methods {
            static fn Abs(a: i32) -> u32;
            static fn CbitHighZero_u32_0(u: u32) -> i32 = "CbitHighZero";
            static fn CbitHighZero_u64_1(uu: u64) -> i32 = "CbitHighZero";
            static fn CombineHash_i32_i32_1(n1: i32, n2: i32) -> i32 = "CombineHash";
            static fn CombineHash_u32_u32_0(u1: u32, u2: u32) -> u32 = "CombineHash";
            static fn DangerousMakeTwosComplement(d: __il::Gc<__il::Il2CppArray<u32>>);
            static fn GetDoubleFromParts(sign: i32, exp: i32, man: u64) -> f64;
            static fn GetDoubleParts(dbl: f64, sign: __il::ByRefMut<i32>, exp: __il::ByRefMut<i32>, man: __il::ByRefMut<u64>, fFinite: __il::ByRefMut<bool>);
            static fn MakeUlong(uHi: u32, uLo: u32) -> u64;
        }
    }
}
