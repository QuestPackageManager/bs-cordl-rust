use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+AbstractFpCurve")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "AbstractFpCurve", feature = "Org+BouncyCastle+Math+EC+AbstractFpCurve")]
    class AbstractFpCurve: crate::Org::BouncyCastle::Math::EC::ECCurve, contract = AbstractFpCurve_Methods {
        methods {
            virtual(36) fn DecompressPoint(yTilde: i32, X1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            static fn ImplRandomFieldElement(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn ImplRandomFieldElementMult(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn IsValidFieldElement(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> bool;
            ctor fn New(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            virtual(7) fn RandomFieldElement(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            virtual(8) fn RandomFieldElementMult(r: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>;
            inst fn _ctor(q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
        }
    }
}
