use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+AbstractECMultiplier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "AbstractECMultiplier", feature = "Org+BouncyCastle+Math+EC+Multiplier+AbstractECMultiplier")]
    class AbstractECMultiplier: __il::Il2CppObject, contract = AbstractECMultiplier_Methods {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::ECMultiplier,
        }
        methods {
            virtual(7) fn CheckResult(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(5) fn Multiply(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            abstract(6) fn MultiplyPositive(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
