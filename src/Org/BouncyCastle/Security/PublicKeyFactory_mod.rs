use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Security+PublicKeyFactory")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Security", "PublicKeyFactory", feature = "Org+BouncyCastle+Security+PublicKeyFactory")]
    class PublicKeyFactory: __il::Il2CppObject {
        methods {
            static fn CreateKey_Il2CppArray0(keyInfoData: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "CreateKey";
            static fn CreateKey_Stream1(inStr: __il::Gc<crate::System::IO::Stream>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "CreateKey";
            static fn CreateKey_SubjectPublicKeyInfo2(keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter> = "CreateKey";
            static fn GetRawKey(keyInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SubjectPublicKeyInfo>, expectedSize: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn IsPkcsDHParam(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) -> bool;
            ctor fn New();
            static fn ReadPkcsDHParam(algOid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, y: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::DHPublicKeyParameters>;
            inst fn _ctor() = ".ctor";
        }
    }
}
