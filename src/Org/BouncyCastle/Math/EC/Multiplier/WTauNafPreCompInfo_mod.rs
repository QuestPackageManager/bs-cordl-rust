use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+WTauNafPreCompInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "WTauNafPreCompInfo", feature = "Org+BouncyCastle+Math+EC+Multiplier+WTauNafPreCompInfo")]
    class WTauNafPreCompInfo: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo,
        }
        fields {
            pub m_preComp: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_PreComp() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>>>;
            virtual(5) fn set_PreComp(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>>>);
        }
    }
}
