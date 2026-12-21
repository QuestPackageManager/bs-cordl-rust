use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+RsaSecretBcpgKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "RsaSecretBcpgKey", feature = "Org+BouncyCastle+Bcpg+RsaSecretBcpgKey")]
    class RsaSecretBcpgKey: crate::Org::BouncyCastle::Bcpg::BcpgObject {
        implements {
            crate::Org::BouncyCastle::Bcpg::IBcpgKey,
        }
        fields {
            pub d: __il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>,
            pub p: __il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>,
            pub q: __il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>,
            pub u: __il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>,
            pub expP: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub expQ: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub crt: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
        }
        methods {
            virtual(5) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            virtual(4) fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_BigInteger_BigInteger_BigInteger1(d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_BigInteger_BigInteger_BigInteger1(d: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, p: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, q: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn get_CrtCoefficient() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_Format() -> __il::Gc<__il::Il2CppString>;
            inst fn get_Modulus() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PrimeExponentP() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PrimeExponentQ() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PrimeP() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PrimeQ() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_PrivateExponent() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
        }
    }
}
