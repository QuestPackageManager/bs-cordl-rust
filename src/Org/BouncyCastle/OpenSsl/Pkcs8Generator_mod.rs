use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+OpenSsl+Pkcs8Generator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.OpenSsl", "Pkcs8Generator", feature = "Org+BouncyCastle+OpenSsl+Pkcs8Generator")]
    class Pkcs8Generator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Utilities::IO::Pem::PemObjectGenerator,
        }
        fields {
            pub password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub algorithm: __il::Gc<__il::Il2CppString>,
            pub iterationCount: i32,
            pub privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            inst fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>;
            ctor fn New_AsymmetricKeyParameter0(privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>);
            ctor fn New_Il2CppString1(privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, algorithm: __il::Gc<__il::Il2CppString>);
            inst fn _ctor_AsymmetricKeyParameter0(privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) = ".ctor";
            inst fn _ctor_Il2CppString1(privKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, algorithm: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn set_IterationCount(value: i32);
            inst fn set_Password(value: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>);
            inst fn set_SecureRandom(value: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
        }
    }
}
