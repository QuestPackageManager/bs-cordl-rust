use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ECPointMap")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ECPointMap", feature = "Org+BouncyCastle+Math+EC+ECPointMap")]
    interface ECPointMap, contract = ECPointMap_Methods {
        methods {
            virtual(0) fn Map(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
        }
    }
}
