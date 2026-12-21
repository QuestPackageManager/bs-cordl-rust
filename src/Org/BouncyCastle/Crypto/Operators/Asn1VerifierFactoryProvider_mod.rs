use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Crypto+Operators+Asn1VerifierFactoryProvider")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Crypto.Operators", "Asn1VerifierFactoryProvider", feature = "Org+BouncyCastle+Crypto+Operators+Asn1VerifierFactoryProvider")]
    class Asn1VerifierFactoryProvider: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Crypto::IVerifierFactoryProvider,
        }
        fields {
            pub publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
        }
        methods {
            inst fn CreateVerifierFactory(algorithmDetails: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::IVerifierFactory>;
            ctor fn New(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            inst fn _ctor(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn get_SignatureAlgNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
        }
    }
}
