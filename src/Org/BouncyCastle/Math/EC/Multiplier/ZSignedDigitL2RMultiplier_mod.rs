use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+ZSignedDigitL2RMultiplier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "ZSignedDigitL2RMultiplier", feature = "Org+BouncyCastle+Math+EC+Multiplier+ZSignedDigitL2RMultiplier")]
    class ZSignedDigitL2RMultiplier: crate::Org::BouncyCastle::Math::EC::Multiplier::AbstractECMultiplier {
        methods {
            virtual(6) fn MultiplyPositive(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
