use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+GlvMultiplier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "GlvMultiplier", feature = "Org+BouncyCastle+Math+EC+Multiplier+GlvMultiplier")]
    class GlvMultiplier: crate::Org::BouncyCastle::Math::EC::Multiplier::AbstractECMultiplier {
        fields {
            pub curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>,
            pub glvEndomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::GlvEndomorphism>,
        }
        methods {
            virtual(6) fn MultiplyPositive(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, glvEndomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::GlvEndomorphism>);
            inst fn _ctor(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, glvEndomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::GlvEndomorphism>) = ".ctor";
        }
    }
}
