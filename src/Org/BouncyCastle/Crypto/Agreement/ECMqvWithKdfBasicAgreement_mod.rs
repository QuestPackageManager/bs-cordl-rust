use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Agreement+ECMqvWithKdfBasicAgreement")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Agreement", "ECMqvWithKdfBasicAgreement", feature = "Org+BouncyCastle+Crypto+Agreement+ECMqvWithKdfBasicAgreement")]
    class ECMqvWithKdfBasicAgreement: crate::Org::BouncyCastle::Crypto::Agreement::ECMqvBasicAgreement {
        fields {
            pub algorithm: __il::Gc<__il::Il2CppString>,
            pub kdf: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationFunction>,
        }
        methods {
            inst fn BigIntToBytes(r: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(9) fn CalculateAgreement(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::ICipherParameters>) -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            ctor fn New(algorithm: __il::Gc<__il::Il2CppString>, kdf: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationFunction>);
            inst fn _ctor(algorithm: __il::Gc<__il::Il2CppString>, kdf: __il::Gc<crate::Org::BouncyCastle::Crypto::IDerivationFunction>) = ".ctor";
        }
    }
}
