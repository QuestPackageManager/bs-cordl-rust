use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+Raw+Nat256")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.Raw", "Nat256", feature = "Org+BouncyCastle+Math+Raw+Nat256")]
    class Nat256: __il::Il2CppObject, contract = Nat256_Methods {
        consts {
            M: u64 = 4294967295u64;
        }
        methods {
            static fn AddBothTo_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> u32 = "AddBothTo";
            static fn AddBothTo_i32_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u32>>, yOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> u32 = "AddBothTo";
            static fn AddToEachOther(u: __il::Gc<__il::Il2CppArray<u32>>, uOff: i32, v: __il::Gc<__il::Il2CppArray<u32>>, vOff: i32) -> u32;
            static fn AddTo_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> u32 = "AddTo";
            static fn AddTo_i32_Il2CppArray_i32_u32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32, cIn: u32) -> u32 = "AddTo";
            static fn Add_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> u32 = "Add";
            static fn Add_i32_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u32>>, yOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> u32 = "Add";
            static fn Copy64_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u64>>, z: __il::Gc<__il::Il2CppArray<u64>>) = "Copy64";
            static fn Copy64_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u64>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<u64>>, zOff: i32) = "Copy64";
            static fn Copy_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) = "Copy";
            static fn Copy_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) = "Copy";
            static fn Create() -> __il::Gc<__il::Il2CppArray<u32>>;
            static fn Create64() -> __il::Gc<__il::Il2CppArray<u64>>;
            static fn CreateExt() -> __il::Gc<__il::Il2CppArray<u32>>;
            static fn CreateExt64() -> __il::Gc<__il::Il2CppArray<u64>>;
            static fn Diff(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u32>>, yOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> bool;
            static fn Eq(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>) -> bool;
            static fn Eq64(x: __il::Gc<__il::Il2CppArray<u64>>, y: __il::Gc<__il::Il2CppArray<u64>>) -> bool;
            static fn FromBigInteger(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u32>>;
            static fn FromBigInteger64(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u64>>;
            static fn GetBit(x: __il::Gc<__il::Il2CppArray<u32>>, bit: i32) -> u32;
            static fn Gte_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>) -> bool = "Gte";
            static fn Gte_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u32>>, yOff: i32) -> bool = "Gte";
            static fn IsOne(x: __il::Gc<__il::Il2CppArray<u32>>) -> bool;
            static fn IsOne64(x: __il::Gc<__il::Il2CppArray<u64>>) -> bool;
            static fn IsZero(x: __il::Gc<__il::Il2CppArray<u32>>) -> bool;
            static fn IsZero64(x: __il::Gc<__il::Il2CppArray<u64>>) -> bool;
            static fn Mul33Add(w: u32, x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u32>>, yOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> u64;
            static fn Mul33DWordAdd(x: u32, y: u64, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> u32;
            static fn Mul33WordAdd(x: u32, y: u32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> u32;
            static fn MulAddTo_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, zz: __il::Gc<__il::Il2CppArray<u32>>) -> u32 = "MulAddTo";
            static fn MulAddTo_i32_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u32>>, yOff: i32, zz: __il::Gc<__il::Il2CppArray<u32>>, zzOff: i32) -> u32 = "MulAddTo";
            static fn MulByWord(x: u32, z: __il::Gc<__il::Il2CppArray<u32>>) -> u32;
            static fn MulByWordAddTo(x: u32, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> u32;
            static fn MulWord(x: u32, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> u32;
            static fn MulWordAddTo(x: u32, y: __il::Gc<__il::Il2CppArray<u32>>, yOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> u32;
            static fn MulWordDwordAdd(x: u32, y: u64, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> u32;
            static fn Mul_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, zz: __il::Gc<__il::Il2CppArray<u32>>) = "Mul";
            static fn Mul_i32_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u32>>, yOff: i32, zz: __il::Gc<__il::Il2CppArray<u32>>, zzOff: i32) = "Mul";
            ctor fn New();
            static fn Square_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, zz: __il::Gc<__il::Il2CppArray<u32>>) = "Square";
            static fn Square_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, zz: __il::Gc<__il::Il2CppArray<u32>>, zzOff: i32) = "Square";
            static fn SubBothFrom(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> i32;
            static fn SubFrom_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> i32 = "SubFrom";
            static fn SubFrom_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> i32 = "SubFrom";
            static fn Sub_Il2CppArray0(x: __il::Gc<__il::Il2CppArray<u32>>, y: __il::Gc<__il::Il2CppArray<u32>>, z: __il::Gc<__il::Il2CppArray<u32>>) -> i32 = "Sub";
            static fn Sub_i32_i32_Il2CppArray_i32_1(x: __il::Gc<__il::Il2CppArray<u32>>, xOff: i32, y: __il::Gc<__il::Il2CppArray<u32>>, yOff: i32, z: __il::Gc<__il::Il2CppArray<u32>>, zOff: i32) -> i32 = "Sub";
            static fn ToBigInteger(x: __il::Gc<__il::Il2CppArray<u32>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ToBigInteger64(x: __il::Gc<__il::Il2CppArray<u64>>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn Zero(z: __il::Gc<__il::Il2CppArray<u32>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
