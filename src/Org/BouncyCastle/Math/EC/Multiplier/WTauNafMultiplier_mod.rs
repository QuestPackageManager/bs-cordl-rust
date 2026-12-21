use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+WTauNafMultiplier")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "WTauNafMultiplier", feature = "Org+BouncyCastle+Math+EC+Multiplier+WTauNafMultiplier")]
    class WTauNafMultiplier: crate::Org::BouncyCastle::Math::EC::Multiplier::AbstractECMultiplier {
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Multiplier+WTauNafMultiplier+WTauNafCallback")]
            pub WTauNafCallback = crate::Org::BouncyCastle::Math::EC::Multiplier::WTauNafMultiplier_WTauNafCallback;
        }
        methods {
            static fn MultiplyFromWTnaf(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>, u: __il::Gc<__il::Il2CppArray<i8>>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>;
            virtual(6) fn MultiplyPositive(point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            inst fn MultiplyWTnaf(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>, lambda: __il::Gc<crate::Org::BouncyCastle::Math::EC::Abc::ZTauElement>, a: i8, mu: i8) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+WTauNafMultiplier+WTauNafCallback"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "WTauNafMultiplier/WTauNafCallback", feature = "Org+BouncyCastle+Math+EC+Multiplier+WTauNafMultiplier+WTauNafCallback")]
    class WTauNafMultiplier_WTauNafCallback: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::IPreCompCallback,
        }
        fields {
            pub m_p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>,
            pub m_a: i8,
        }
        methods {
            ctor fn New(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>, a: i8);
            inst fn Precompute(existing: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            inst fn _ctor(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::AbstractF2mPoint>, a: i8) = ".ctor";
        }
    }
}
