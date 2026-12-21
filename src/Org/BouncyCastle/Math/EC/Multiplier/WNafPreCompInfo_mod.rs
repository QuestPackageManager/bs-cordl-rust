use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+WNafPreCompInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "WNafPreCompInfo", feature = "Org+BouncyCastle+Math+EC+Multiplier+WNafPreCompInfo")]
    class WNafPreCompInfo: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo,
        }
        fields {
            pub m_promotionCountdown: i32,
            pub m_confWidth: i32,
            pub m_preComp: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>,
            pub m_preCompNeg: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>,
            pub m_twice: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
            pub m_width: i32,
        }
        methods {
            inst fn DecrementPromotionCountdown() -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(5) fn get_ConfWidth() -> i32;
            virtual(4) fn get_IsPromoted() -> bool;
            virtual(7) fn get_PreComp() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>;
            virtual(9) fn get_PreCompNeg() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>;
            inst fn get_PromotionCountdown() -> i32;
            virtual(11) fn get_Twice() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            virtual(13) fn get_Width() -> i32;
            virtual(6) fn set_ConfWidth(value: i32);
            virtual(8) fn set_PreComp(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>);
            virtual(10) fn set_PreCompNeg(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>>>);
            inst fn set_PromotionCountdown(value: i32);
            virtual(12) fn set_Twice(value: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
            virtual(14) fn set_Width(value: i32);
        }
    }
}
