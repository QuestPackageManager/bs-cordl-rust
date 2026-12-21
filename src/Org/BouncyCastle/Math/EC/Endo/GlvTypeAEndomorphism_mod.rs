use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Endo+GlvTypeAEndomorphism")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Endo", "GlvTypeAEndomorphism", feature = "Org+BouncyCastle+Math+EC+Endo+GlvTypeAEndomorphism")]
    class GlvTypeAEndomorphism: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism,
            crate::Org::BouncyCastle::Math::EC::Endo::GlvEndomorphism,
        }
        fields {
            pub m_parameters: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::GlvTypeAParameters>,
            pub m_pointMap: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>,
        }
        methods {
            virtual(7) fn DecomposeScalar(k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            ctor fn New(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, parameters: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::GlvTypeAParameters>);
            inst fn _ctor(curve: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>, parameters: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::GlvTypeAParameters>) = ".ctor";
            virtual(9) fn get_HasEfficientPointMap() -> bool;
            virtual(8) fn get_PointMap() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPointMap>;
        }
    }
}
