use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+FpFieldElement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "FpFieldElement", feature = "Org+BouncyCastle+Math+EC+FpFieldElement")]
    class FpFieldElement: crate::Org::BouncyCastle::Math::EC::AbstractFpFieldElement {
        fields {
            pub q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            virtual(7) fn Add(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(8) fn AddOne() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            static fn CalculateResidue(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn CheckSqrt(z: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(11) fn Divide(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(35) fn Equals_FpFieldElement1(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::FpFieldElement>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(14) fn Invert() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            inst fn LucasSequence(P: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, Q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(27) fn ModAdd(x1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(28) fn ModDouble(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(29) fn ModHalf(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(30) fn ModHalfAbs(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(31) fn ModInverse(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(32) fn ModMult(x1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(33) fn ModReduce(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(34) fn ModSubtract(x1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(10) fn Multiply(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(19) fn MultiplyMinusProduct(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(20) fn MultiplyPlusProduct(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(12) fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            ctor fn New_BigInteger1(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_BigInteger_BigInteger0(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(15) fn Sqrt() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(13) fn Square() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(21) fn SquareMinusProduct(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(22) fn SquarePlusProduct(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(9) fn Subtract(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(4) fn ToBigInteger() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn _ctor_BigInteger1(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger0(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            virtual(5) fn get_FieldName() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_FieldSize() -> i32;
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
