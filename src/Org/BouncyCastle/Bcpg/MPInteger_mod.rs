use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+MPInteger")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "MPInteger", feature = "Org+BouncyCastle+Bcpg+MPInteger")]
    class MPInteger: crate::Org::BouncyCastle::Bcpg::BcpgObject {
        fields {
            pub val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            virtual(5) fn Encode_BcpgOutputStream0(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>) = "Encode";
            static fn Encode_BigInteger1(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>, val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = "Encode";
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_BigInteger1(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_BigInteger1(val: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_Value() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
