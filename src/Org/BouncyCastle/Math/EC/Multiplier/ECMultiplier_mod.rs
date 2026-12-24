use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+ECMultiplier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "ECMultiplier", feature = "Org+BouncyCastle+Math+EC+Multiplier+ECMultiplier")]
    interface ECMultiplier, contract = ECMultiplier_Methods {
        methods {
            virtual(0) fn Multiply(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
        }
    }
}
