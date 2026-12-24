use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+AbstractF2mCurve")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "AbstractF2mCurve", feature = "Org+BouncyCastle+Math+EC+AbstractF2mCurve")]
    class AbstractF2mCurve: crate::Org::BouncyCastle::Math::EC::ECCurve, contract = AbstractF2mCurve_Methods {
        fields {
            pub si: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>,
        }
        methods {
            static fn BuildField(m: i32, k1: i32, k2: i32, k3: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::Field::IFiniteField>;
            virtual(13) fn CreatePoint(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, withCompression: bool) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(36) fn DecompressPoint(yTilde: i32, X1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(40) fn GetSi() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            static fn ImplRandomFieldElementMult(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, m: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn Inverse(m: i32, ks: __il::Gc<__il::Il2CppArray<i32>>, x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn IsValidFieldElement(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            ctor fn New(m: i32, k1: i32, k2: i32, k3: i32);
            virtual(7) fn RandomFieldElement(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(8) fn RandomFieldElementMult(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            inst fn SolveQuadraticEquation(beta: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            inst fn _ctor(m: i32, k1: i32, k2: i32, k3: i32) = ".ctor";
            virtual(41) fn get_IsKoblitz() -> bool;
        }
    }
}
