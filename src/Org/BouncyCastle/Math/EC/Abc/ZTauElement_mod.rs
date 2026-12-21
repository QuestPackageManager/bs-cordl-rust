use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Abc+ZTauElement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Abc", "ZTauElement", feature = "Org+BouncyCastle+Math+EC+Abc+ZTauElement")]
    class ZTauElement: __il::Il2CppObject {
        fields {
            pub u: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub v: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            ctor fn New(u: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, v: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor(u: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, v: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
        }
    }
}
