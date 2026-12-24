use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ECFieldElement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ECFieldElement", feature = "Org+BouncyCastle+Math+EC+ECFieldElement")]
    class ECFieldElement: __il::Il2CppObject, contract = ECFieldElement_Methods {
        methods {
            abstract(7) fn Add(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            abstract(8) fn AddOne() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            abstract(11) fn Divide(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(25) fn Equals_ECFieldElement1(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(26) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(2) fn GetHashCode() -> i32;
            abstract(14) fn Invert() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            abstract(10) fn Multiply(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(19) fn MultiplyMinusProduct(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(20) fn MultiplyPlusProduct(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            abstract(12) fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            ctor fn New();
            abstract(15) fn Sqrt() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            abstract(13) fn Square() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(21) fn SquareMinusProduct(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(22) fn SquarePlusProduct(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(23) fn SquarePow(pow: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            abstract(9) fn Subtract(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(24) fn TestBitZero() -> bool;
            abstract(4) fn ToBigInteger() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor() = ".ctor";
            virtual(16) fn get_BitLength() -> i32;
            abstract(5) fn get_FieldName() -> __il::Gc<__il::Il2CppString>;
            abstract(6) fn get_FieldSize() -> i32;
            virtual(17) fn get_IsOne() -> bool;
            virtual(18) fn get_IsZero() -> bool;
        }
    }
}
