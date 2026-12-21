use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Parameters+Gost3410ValidationParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Parameters", "Gost3410ValidationParameters", feature = "Org+BouncyCastle+Crypto+Parameters+Gost3410ValidationParameters")]
    class Gost3410ValidationParameters: __il::Il2CppObject {
        fields {
            pub x0: i32,
            pub c: i32,
            pub x0L: i64,
            pub cL: i64,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_i32_i32_0(x0: i32, c: i32);
            ctor fn New_i64_i64_1(x0L: i64, cL: i64);
            inst fn _ctor_i32_i32_0(x0: i32, c: i32) = ".ctor";
            inst fn _ctor_i64_i64_1(x0L: i64, cL: i64) = ".ctor";
            inst fn get_C() -> i32;
            inst fn get_CL() -> i64;
            inst fn get_X0() -> i32;
            inst fn get_X0L() -> i64;
        }
    }
}
