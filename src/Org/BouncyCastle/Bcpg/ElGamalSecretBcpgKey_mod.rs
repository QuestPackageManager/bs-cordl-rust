use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+ElGamalSecretBcpgKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "ElGamalSecretBcpgKey", feature = "Org+BouncyCastle+Bcpg+ElGamalSecretBcpgKey")]
    class ElGamalSecretBcpgKey: crate::Org::BouncyCastle::Bcpg::BcpgObject {
        implements {
            crate::Org::BouncyCastle::Bcpg::IBcpgKey,
        }
        fields {
            pub x: __il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>,
        }
        methods {
            virtual(5) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            virtual(4) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_BigInteger1(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_BigInteger1(x: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_Format() -> __il::Gc<__il::Il2CppString>;
            inst fn get_X() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
