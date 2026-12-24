use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Endo+EndoUtilities")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Endo", "EndoUtilities", feature = "Org+BouncyCastle+Math+EC+Endo+EndoUtilities")]
    class EndoUtilities: __il::Il2CppObject, contract = EndoUtilities_Methods {
        types {
            #[cfg(feature = "Org+BouncyCastle+Math+EC+Endo+EndoUtilities+MapPointCallback")]
            pub MapPointCallback = crate::Org::BouncyCastle::Math::EC::Endo::EndoUtilities_MapPointCallback;
        }
        methods {
            static fn CalculateB(k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, t: i32) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            static fn DecomposeScalar(p: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ScalarSplitParameters>, k: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            static fn MapPoint(endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>, p: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Endo+EndoUtilities+MapPointCallback")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Endo", "EndoUtilities/MapPointCallback", feature = "Org+BouncyCastle+Math+EC+Endo+EndoUtilities+MapPointCallback")]
    class EndoUtilities_MapPointCallback: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Math::EC::Multiplier::IPreCompCallback,
        }
        fields {
            pub m_endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>,
            pub m_point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>,
        }
        methods {
            inst fn CheckExisting(existingEndo: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::EndoPreCompInfo>, endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>) -> bool;
            ctor fn New(endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>);
            inst fn Precompute(existing: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
            inst fn _ctor(endomorphism: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ECEndomorphism>, point: __il::Gc<crate::Org::BouncyCastle::Math::EC::ECPoint>) = ".ctor";
        }
    }
}
