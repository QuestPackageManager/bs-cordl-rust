use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Custom+Sec+SecT409FieldElement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Custom.Sec", "SecT409FieldElement", feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecT409FieldElement")]
    class SecT409FieldElement: crate::Org::BouncyCastle::Math::EC::AbstractF2mFieldElement {
        fields {
            pub x: __il::Gc<__il::Il2CppArray<u64>>,
        }
        methods {
            virtual(7) fn Add(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(8) fn AddOne() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(11) fn Divide(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(25) fn Equals_ECFieldElement1(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(35) fn Equals_SecT409FieldElement2(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecT409FieldElement>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(27) fn HalfTrace() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(14) fn Invert() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(10) fn Multiply(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(19) fn MultiplyMinusProduct(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(20) fn MultiplyPlusProduct(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(12) fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            ctor fn New_1();
            ctor fn New_BigInteger0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_Il2CppArray2(x: __il::Gc<__il::Il2CppArray<u64>>);
            virtual(15) fn Sqrt() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(13) fn Square() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(21) fn SquareMinusProduct(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(22) fn SquarePlusProduct(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(23) fn SquarePow(pow: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(9) fn Subtract(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(24) fn TestBitZero() -> bool;
            virtual(4) fn ToBigInteger() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(29) fn Trace() -> i32;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_BigInteger0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_Il2CppArray2(x: __il::Gc<__il::Il2CppArray<u64>>) = ".ctor";
            virtual(5) fn get_FieldName() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_FieldSize() -> i32;
            virtual(28) fn get_HasFastTrace() -> bool;
            virtual(17) fn get_IsOne() -> bool;
            virtual(18) fn get_IsZero() -> bool;
            virtual(32) fn get_K1() -> i32;
            virtual(33) fn get_K2() -> i32;
            virtual(34) fn get_K3() -> i32;
            virtual(31) fn get_M() -> i32;
            virtual(30) fn get_Representation() -> i32;
        }
    }
}
