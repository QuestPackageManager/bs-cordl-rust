use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Raw+Nat320")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Raw", "Nat320", feature = "Org+BouncyCastle+Math+Raw+Nat320")]
    class Nat320: __il::Il2CppObject, contract = Nat320_Methods {
        methods {
            static fn Copy64_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>) = "Copy64";
            static fn Copy64_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u64>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<u64>>, zOff: i32) = "Copy64";
            static fn Create64() -> __il::Gc<__il::Il2CppArray<u64>>;
            static fn CreateExt64() -> __il::Gc<__il::Il2CppArray<u64>>;
            static fn Eq64(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>) -> bool;
            static fn FromBigInteger64(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u64>>;
            static fn IsOne64(x: __il::Gc<__il::Il2CppArray<u64>>) -> bool;
            static fn IsZero64(x: __il::Gc<__il::Il2CppArray<u64>>) -> bool;
            ctor fn New();
            static fn ToBigInteger64(x: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor() = ".ctor";
        }
    }
}
