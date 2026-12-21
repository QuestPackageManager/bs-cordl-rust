use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+Asn1SignatureFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "Asn1SignatureFactory", feature = "Org+BouncyCastle+Crypto+Operators+Asn1SignatureFactory")]
    class Asn1SignatureFactory: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::ISignatureFactory,
        }
        fields {
            pub algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub algorithm: __il::Gc<__il::Il2CppString>,
            pub privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn CreateCalculator() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCalculator>;
            ctor fn New_Il2CppString_AsymmetricKeyParameter0(algorithm: __il::Gc<__il::Il2CppString>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_SecureRandom1(algorithm: __il::Gc<__il::Il2CppString>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_Il2CppString_AsymmetricKeyParameter0(algorithm: __il::Gc<__il::Il2CppString>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_SecureRandom1(algorithm: __il::Gc<__il::Il2CppString>, privateKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
            inst fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
            static fn get_SignatureAlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
