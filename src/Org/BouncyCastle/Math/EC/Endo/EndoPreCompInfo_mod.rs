use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Endo+EndoPreCompInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Endo", "EndoPreCompInfo", feature = "Org+BouncyCastle+Math+EC+Endo+EndoPreCompInfo")]
    class EndoPreCompInfo: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo,
        }
        fields {
            pub m_endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>,
            pub m_mappedPoint: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Endomorphism() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>;
            virtual(6) fn get_MappedPoint() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(5) fn set_Endomorphism(value: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>);
            virtual(7) fn set_MappedPoint(value: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
        }
    }
}
