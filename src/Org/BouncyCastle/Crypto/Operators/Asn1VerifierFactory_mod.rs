use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+Asn1VerifierFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "Asn1VerifierFactory", feature = "Org+BouncyCastle+Crypto+Operators+Asn1VerifierFactory")]
    class Asn1VerifierFactory: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IVerifierFactory,
        }
        fields {
            pub algID: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
        }
        methods {
            inst fn CreateCalculator() -> __il::Gc<crate::Org::BouncyCastle::Crypto::IStreamCalculator>;
            ctor fn New_AlgorithmIdentifier1(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_Il2CppString0(algorithm: __il::Gc<__il::Il2CppString>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn _ctor_AlgorithmIdentifier1(algorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_Il2CppString0(algorithm: __il::Gc<__il::Il2CppString>, publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn get_AlgorithmDetails() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
