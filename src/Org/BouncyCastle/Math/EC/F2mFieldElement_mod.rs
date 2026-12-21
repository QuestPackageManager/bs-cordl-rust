use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+F2mFieldElement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "F2mFieldElement", feature = "Org+BouncyCastle+Math+EC+F2mFieldElement")]
    class F2mFieldElement: crate::Org::BouncyCastle::Math::EC::AbstractF2mFieldElement {
        fields {
            pub representation: i32,
            pub m: i32,
            pub ks: __il::Gc<__il::Il2CppArray<i32>>,
            pub x: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>,
        }
        consts {
            Gnb: i32 = 1i32;
            Ppb: i32 = 3i32;
            Tpb: i32 = 2i32;
        }
        methods {
            virtual(7) fn Add(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(8) fn AddOne() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            static fn CheckFieldElements(a: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>);
            virtual(11) fn Divide(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(30) fn Equals_F2mFieldElement1(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::F2mFieldElement>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(14) fn Invert() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(10) fn Multiply(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(19) fn MultiplyMinusProduct(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(20) fn MultiplyPlusProduct(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(12) fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            ctor fn New_Il2CppArray_LongArray2(m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>);
            ctor fn New_i32_BigInteger1(m: i32, k: i32, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_i32_i32_i32_BigInteger0(m: i32, k1: i32, k2: i32, k3: i32, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(15) fn Sqrt() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(13) fn Square() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(21) fn SquareMinusProduct(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(22) fn SquarePlusProduct(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(23) fn SquarePow(pow: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(9) fn Subtract(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(24) fn TestBitZero() -> bool;
            virtual(4) fn ToBigInteger() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor_Il2CppArray_LongArray2(m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::LongArray>) = ".ctor";
            inst fn _ctor_i32_BigInteger1(m: i32, k: i32, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_i32_i32_i32_BigInteger0(m: i32, k1: i32, k2: i32, k3: i32, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            virtual(16) fn get_BitLength() -> i32;
            virtual(5) fn get_FieldName() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_FieldSize() -> i32;
            virtual(17) fn get_IsOne() -> bool;
            virtual(18) fn get_IsZero() -> bool;
            inst fn get_K1() -> i32;
            inst fn get_K2() -> i32;
            inst fn get_K3() -> i32;
            inst fn get_M() -> i32;
            inst fn get_Representation() -> i32;
        }
    }
}
