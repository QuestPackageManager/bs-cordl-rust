use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+ScaleYNegateXPointMap")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC", "ScaleYNegateXPointMap", feature = "Org+BouncyCastle+Math+EC+ScaleYNegateXPointMap")]
    class ScaleYNegateXPointMap: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::ECPointMap,
        }
        fields {
            pub scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>,
        }
        methods {
            virtual(5) fn Map(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>);
            inst fn _ctor(scale: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECFieldElement>) = ".ctor";
        }
    }
}
