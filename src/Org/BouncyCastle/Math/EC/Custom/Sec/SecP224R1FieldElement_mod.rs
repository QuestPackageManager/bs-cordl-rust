use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Custom+Sec+SecP224R1FieldElement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Custom.Sec", "SecP224R1FieldElement", feature = "Org+BouncyCastle+Math+EC+Custom+Sec+SecP224R1FieldElement")]
    class SecP224R1FieldElement: crate::Org::BouncyCastle::Math::EC::AbstractFpFieldElement {
        fields {
            pub x: __il::Gc<__il::Il2CppArray<u32>>,
        }
        methods {
            virtual(7) fn Add(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(8) fn AddOne() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(11) fn Divide(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(25) fn Equals_ECFieldElement1(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(27) fn Equals_SecP224R1FieldElement2(other: __il::Gc<crate::Org::BouncyCastle::Math::EC::Custom::Sec::SecP224R1FieldElement>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            virtual(14) fn Invert() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            static fn IsSquare(x: __il::Gc<__il::Il2CppArray<u32>>) -> bool;
            virtual(10) fn Multiply(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(12) fn Negate() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            ctor fn New_1();
            ctor fn New_BigInteger0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_Il2CppArray2(x: __il::Gc<__il::Il2CppArray<u32>>);
            static fn RM(nc: __il::Gc<__il::Il2CppArray<u32>>, d0: __il::Gc<__il::Il2CppArray<u32>>, e0: __il::Gc<__il::Il2CppArray<u32>>, d1: __il::Gc<__il::Il2CppArray<u32>>, e1: __il::Gc<__il::Il2CppArray<u32>>, f1: __il::Gc<__il::Il2CppArray<u32>>, t: __il::Gc<__il::Il2CppArray<u32>>);
            static fn RP(nc: __il::Gc<__il::Il2CppArray<u32>>, d1: __il::Gc<__il::Il2CppArray<u32>>, e1: __il::Gc<__il::Il2CppArray<u32>>, f1: __il::Gc<__il::Il2CppArray<u32>>, t: __il::Gc<__il::Il2CppArray<u32>>);
            static fn RS(d: __il::Gc<__il::Il2CppArray<u32>>, e: __il::Gc<__il::Il2CppArray<u32>>, f: __il::Gc<__il::Il2CppArray<u32>>, t: __il::Gc<__il::Il2CppArray<u32>>);
            virtual(15) fn Sqrt() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(13) fn Square() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(9) fn Subtract(b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(24) fn TestBitZero() -> bool;
            virtual(4) fn ToBigInteger() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn TrySqrt(nc: __il::Gc<__il::Il2CppArray<u32>>, r: __il::Gc<__il::Il2CppArray<u32>>, t: __il::Gc<__il::Il2CppArray<u32>>) -> bool;
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_BigInteger0(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_Il2CppArray2(x: __il::Gc<__il::Il2CppArray<u32>>) = ".ctor";
            virtual(5) fn get_FieldName() -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn get_FieldSize() -> i32;
            virtual(17) fn get_IsOne() -> bool;
            virtual(18) fn get_IsZero() -> bool;
        }
    }
}
