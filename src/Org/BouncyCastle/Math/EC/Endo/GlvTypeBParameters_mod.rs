use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Endo+GlvTypeBParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Endo", "GlvTypeBParameters", feature = "Org+BouncyCastle+Math+EC+Endo+GlvTypeBParameters")]
    class GlvTypeBParameters: __il::Il2CppObject {
        fields {
            pub m_beta: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_lambda: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_splitParams: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ScalarSplitParameters>,
        }
        methods {
            ctor fn New_Il2CppArray_Il2CppArray_BigInteger_BigInteger_i32_0(beta: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lambda: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, v1: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, v2: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, g1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, bits: i32);
            ctor fn New_ScalarSplitParameters1(beta: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lambda: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, splitParams: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ScalarSplitParameters>);
            inst fn _ctor_Il2CppArray_Il2CppArray_BigInteger_BigInteger_i32_0(beta: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lambda: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, v1: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, v2: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, g1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, bits: i32) = ".ctor";
            inst fn _ctor_ScalarSplitParameters1(beta: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, lambda: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, splitParams: __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ScalarSplitParameters>) = ".ctor";
            virtual(4) fn get_Beta() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(11) fn get_Bits() -> i32;
            virtual(9) fn get_G1() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(10) fn get_G2() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(5) fn get_Lambda() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn get_SplitParams() -> __il::Gc<crate::Org::BouncyCastle::Math::EC::Endo::ScalarSplitParameters>;
            virtual(7) fn get_V1() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
            virtual(8) fn get_V2() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>;
        }
    }
}
