use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Endo+GlvEndomorphism")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Endo", "GlvEndomorphism", feature = "Org+BouncyCastle+Math+EC+Endo+GlvEndomorphism")]
    interface GlvEndomorphism, contract = GlvEndomorphism_Methods {
        implements {
            crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism,
        }
        methods {
            virtual(0) fn DecomposeScalar(k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
        }
    }
}
