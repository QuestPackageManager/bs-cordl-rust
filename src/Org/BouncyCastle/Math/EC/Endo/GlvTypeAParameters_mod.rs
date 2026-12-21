use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Endo+GlvTypeAParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Endo", "GlvTypeAParameters", feature = "Org+BouncyCastle+Math+EC+Endo+GlvTypeAParameters")]
    class GlvTypeAParameters: __il::Il2CppObject {
        fields {
            pub m_i: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_lambda: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_splitParams: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ScalarSplitParameters>,
        }
        methods {
            ctor fn New(i: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lambda: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, splitParams: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ScalarSplitParameters>);
            inst fn _ctor(i: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lambda: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, splitParams: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ScalarSplitParameters>) = ".ctor";
            virtual(4) fn get_I() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(5) fn get_Lambda() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn get_SplitParams() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ScalarSplitParameters>;
        }
    }
}
