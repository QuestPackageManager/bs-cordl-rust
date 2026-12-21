use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+FixedPointUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "FixedPointUtilities", feature = "Org+BouncyCastle+Math+EC+Multiplier+FixedPointUtilities")]
    class FixedPointUtilities: __il::Il2CppObject {
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Multiplier+FixedPointUtilities+FixedPointCallback")]
            pub FixedPointCallback = crate::Org::BouncyCastle::Math::EC::Multiplier::FixedPointUtilities_FixedPointCallback;
        }
        methods {
            static fn GetCombSize(c: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECCurve>) -> i32;
            static fn GetFixedPointPreCompInfo(preCompInfo: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::FixedPointPreCompInfo>;
            ctor fn New();
            static fn Precompute(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::FixedPointPreCompInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+FixedPointUtilities+FixedPointCallback"
)]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "FixedPointUtilities/FixedPointCallback", feature = "Org+BouncyCastle+Math+EC+Multiplier+FixedPointUtilities+FixedPointCallback")]
    class FixedPointUtilities_FixedPointCallback: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::IPreCompCallback,
        }
        fields {
            pub m_p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
        }
        methods {
            inst fn CheckExisting(existingFP: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::FixedPointPreCompInfo>, n: i32) -> bool;
            inst fn CheckTable(table: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECLookupTable>, n: i32) -> bool;
            ctor fn New(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
            inst fn Precompute(existing: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            inst fn _ctor(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) = ".ctor";
        }
    }
}
