use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+DsaPublicBcpgKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "DsaPublicBcpgKey", feature = "Org+BouncyCastle+Bcpg+DsaPublicBcpgKey")]
    class DsaPublicBcpgKey: crate::Org::BouncyCastle::Bcpg::BcpgObject {
        implements {
            crate::Org::BouncyCastle::Bcpg::IBcpgKey,
        }
        fields {
            pub p: __il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>,
            pub g: __il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>,
            pub y: __il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>,
        }
        methods {
            virtual(5) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            virtual(4) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_BigInteger_BigInteger_BigInteger_BigInteger1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger_BigInteger_BigInteger1(p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, g: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_Format() -> __il::Gc<__il::Il2CppString>;
            inst fn get_G() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_P() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Q() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Y() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
