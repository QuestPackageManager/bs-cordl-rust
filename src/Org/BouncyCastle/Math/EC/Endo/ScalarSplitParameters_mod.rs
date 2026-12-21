use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Math+EC+Endo+ScalarSplitParameters")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Math.EC.Endo", "ScalarSplitParameters", feature = "Org+BouncyCastle+Math+EC+Endo+ScalarSplitParameters")]
    class ScalarSplitParameters: __il::Il2CppObject {
        fields {
            pub m_v1A: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_v1B: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_v2A: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_v2B: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_g1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_g2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub m_bits: i32,
        }
        methods {
            static fn CheckVector(v: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, name: __il::Gc<__il::Il2CppString>);
            ctor fn New(v1: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, v2: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, g1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, bits: i32);
            inst fn _ctor(v1: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, v2: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Math::BigInteger>>>, g1: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g2: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, bits: i32) = ".ctor";
            virtual(10) fn get_Bits() -> i32;
            virtual(8) fn get_G1() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(9) fn get_G2() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(4) fn get_V1A() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(5) fn get_V1B() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(6) fn get_V2A() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            virtual(7) fn get_V2B() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
