use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+FpCurve")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "FpCurve", feature = "Org+BouncyCastle+Math+EC+FpCurve")]
    class FpCurve: crate::Org::BouncyCastle::Math::EC::AbstractFpCurve {
        fields {
            pub m_q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_infinity: __il::Gc<crate::Org::BouncyCastle::Math::EC::FpPoint>,
        }
        consts {
            FP_DEFAULT_COORDS: i32 = 4i32;
        }
        methods {
            virtual(14) fn CloneCurve() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>;
            virtual(16) fn CreateRawPoint_Il2CppArray__cordl_bool1(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, zs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>>>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            virtual(15) fn CreateRawPoint__cordl_bool0(x: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, y: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint> = "CreateRawPoint";
            virtual(5) fn FromBigInteger(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(21) fn ImportPoint(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New_BigInteger0(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_BigInteger_BigInteger_BigInteger1(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_ECFieldElement_ECFieldElement2(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>);
            ctor fn New_ECFieldElement_ECFieldElement_BigInteger_BigInteger3(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(18) fn SupportsCoordinateSystem(coord: i32) -> bool;
            inst fn _ctor_BigInteger0(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger_BigInteger1(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_ECFieldElement_ECFieldElement2(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) = ".ctor";
            inst fn _ctor_ECFieldElement_ECFieldElement_BigInteger_BigInteger3(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, a: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, b: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>, order: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, cofactor: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            virtual(4) fn get_FieldSize() -> i32;
            virtual(24) fn get_Infinity() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(40) fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
