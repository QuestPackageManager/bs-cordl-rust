use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Endo+ECEndomorphism")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Endo", "ECEndomorphism", feature = "Org+BouncyCastle+Math+EC+Endo+ECEndomorphism")]
    interface ECEndomorphism, contract = ECEndomorphism_Methods {
        methods {
            virtual(1) fn get_HasEfficientPointMap() -> bool;
            virtual(0) fn get_PointMap() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>;
        }
    }
}
