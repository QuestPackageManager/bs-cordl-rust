use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Multiplier+IPreCompCallback")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Multiplier", "IPreCompCallback", feature = "Org+BouncyCastle+Math+EC+Multiplier+IPreCompCallback")]
    interface IPreCompCallback, contract = IPreCompCallback_Methods {
        methods {
            virtual(0) fn Precompute(existing: __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>) -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Multiplier::PreCompInfo>;
        }
    }
}
