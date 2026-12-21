use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+SubjectPublicKeyInfoFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509", "SubjectPublicKeyInfoFactory", feature = "Org+BouncyCastle+X509+SubjectPublicKeyInfoFactory")]
    class SubjectPublicKeyInfoFactory: __il::Il2CppObject {
        methods {
            static fn CreateSubjectPublicKeyInfo(publicKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>;
            static fn ExtractBytes_BigInteger0(encKey: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, bI: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = "ExtractBytes";
            static fn ExtractBytes_i32_BigInteger1(encKey: __il::Gc<__il::Il2CppArray<u8>>, _cordl_size: i32, offSet: i32, bI: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = "ExtractBytes";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
