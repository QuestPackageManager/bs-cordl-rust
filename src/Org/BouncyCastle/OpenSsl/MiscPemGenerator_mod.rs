use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+OpenSsl+MiscPemGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.OpenSsl", "MiscPemGenerator", feature = "Org+BouncyCastle+OpenSsl+MiscPemGenerator")]
    class MiscPemGenerator: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::Utilities::IO::Pem::PemObjectGenerator,
        }
        fields {
            pub obj: __il::Gc<__il::Il2CppObject>,
            pub algorithm: __il::Gc<__il::Il2CppString>,
            pub password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>,
            pub random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>,
        }
        methods {
            static fn CreatePemObject_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject> = "CreatePemObject";
            static fn CreatePemObject_Il2CppString_Il2CppArray_SecureRandom1(obj: __il::Gc<__il::Il2CppObject>, algorithm: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject> = "CreatePemObject";
            static fn EncodePrivateKey(akp: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, keyType: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Utilities::IO::Pem::PemObject>;
            ctor fn New_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>);
            ctor fn New_Il2CppString_Il2CppArray_SecureRandom1(obj: __il::Gc<__il::Il2CppObject>, algorithm: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>);
            inst fn _ctor_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_SecureRandom1(obj: __il::Gc<__il::Il2CppObject>, algorithm: __il::Gc<__il::Il2CppString>, password: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = ".ctor";
        }
    }
}
