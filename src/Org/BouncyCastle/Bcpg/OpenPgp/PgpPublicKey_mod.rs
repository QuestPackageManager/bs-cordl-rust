use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpPublicKey")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpPublicKey", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpPublicKey")]
    class PgpPublicKey: __il::Il2CppObject {
        fields {
            pub keyId: i64,
            pub fingerprint: __il::Gc<__il::Il2CppArray<u8>>,
            pub keyStrength: i32,
            pub publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>,
            pub trustPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>,
            pub keySigs: __il::Gc<crate::System::Collections::IList>,
            pub ids: __il::Gc<crate::System::Collections::IList>,
            pub idTrusts: __il::Gc<crate::System::Collections::IList>,
            pub idSigs: __il::Gc<crate::System::Collections::IList>,
            pub subSigs: __il::Gc<crate::System::Collections::IList>,
        }
        methods {
            static fn AddCert(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, id: __il::Gc<__il::Il2CppObject>, certification: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>;
            static fn AddCertification_Il2CppString_PgpSignature0(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, id: __il::Gc<__il::Il2CppString>, certification: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "AddCertification";
            static fn AddCertification_PgpSignature2(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, certification: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "AddCertification";
            static fn AddCertification_PgpUserAttributeSubpacketVector_PgpSignature1(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, userAttributes: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpUserAttributeSubpacketVector>, certification: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "AddCertification";
            static fn CalculateFingerprint(publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn Encode(outStr: __il::Gc<crate::System::IO::Stream>);
            inst fn GetECKey(algorithm: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Crypto::Parameters::ECPublicKeyParameters>;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetExpirationTimeFromSig(selfSigned: bool, signatureType: i32) -> i64;
            inst fn GetFingerprint() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetKey() -> __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>;
            inst fn GetKeySignatures() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetSignatures() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetSignaturesForId(id: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetSignaturesForUserAttribute(userAttributes: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpUserAttributeSubpacketVector>) -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetSignaturesOfType(signatureType: i32) -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetTrustData() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetUserAttributes() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetUserIds() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetValidSeconds() -> i64;
            inst fn Init();
            inst fn IsRevoked() -> bool;
            ctor fn New_PgpPublicKey4(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>);
            ctor fn New_PgpPublicKey_TrustPacket_IList3(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, trust: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>, subSigs: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_PublicKeyAlgorithmTag_AsymmetricKeyParameter_DateTime0(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, _cordl_time: crate::System::DateTime);
            ctor fn New_PublicKeyPacket1(publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>);
            ctor fn New_PublicKeyPacket_IList_IList6(publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, ids: __il::Gc<crate::System::Collections::IList>, idSigs: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_PublicKeyPacket_TrustPacket_IList2(publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, trustPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>, sigs: __il::Gc<crate::System::Collections::IList>);
            ctor fn New_PublicKeyPacket_TrustPacket_IList_IList_IList_IList5(publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, trustPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>, keySigs: __il::Gc<crate::System::Collections::IList>, ids: __il::Gc<crate::System::Collections::IList>, idTrusts: __il::Gc<crate::System::Collections::IList>, idSigs: __il::Gc<crate::System::Collections::IList>);
            static fn RemoveCert_PgpPublicKey_Il2CppObject0(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, id: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "RemoveCert";
            static fn RemoveCert_PgpSignature1(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, id: __il::Gc<__il::Il2CppObject>, certification: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "RemoveCert";
            static fn RemoveCertification_Il2CppString1(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, id: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "RemoveCertification";
            static fn RemoveCertification_Il2CppString_PgpSignature2(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, id: __il::Gc<__il::Il2CppString>, certification: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "RemoveCertification";
            static fn RemoveCertification_PgpSignature4(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, certification: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "RemoveCertification";
            static fn RemoveCertification_PgpUserAttributeSubpacketVector0(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, userAttributes: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpUserAttributeSubpacketVector>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "RemoveCertification";
            static fn RemoveCertification_PgpUserAttributeSubpacketVector_PgpSignature3(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, userAttributes: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpUserAttributeSubpacketVector>, certification: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey> = "RemoveCertification";
            static fn UpdateDigest(d: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>, b: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            inst fn _ctor_PgpPublicKey4(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) = ".ctor";
            inst fn _ctor_PgpPublicKey_TrustPacket_IList3(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, trust: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>, subSigs: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_PublicKeyAlgorithmTag_AsymmetricKeyParameter_DateTime0(algorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, _cordl_time: crate::System::DateTime) = ".ctor";
            inst fn _ctor_PublicKeyPacket1(publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>) = ".ctor";
            inst fn _ctor_PublicKeyPacket_IList_IList6(publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, ids: __il::Gc<crate::System::Collections::IList>, idSigs: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_PublicKeyPacket_TrustPacket_IList2(publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, trustPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>, sigs: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn _ctor_PublicKeyPacket_TrustPacket_IList_IList_IList_IList5(publicPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>, trustPk: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>, keySigs: __il::Gc<crate::System::Collections::IList>, ids: __il::Gc<crate::System::Collections::IList>, idTrusts: __il::Gc<crate::System::Collections::IList>, idSigs: __il::Gc<crate::System::Collections::IList>) = ".ctor";
            inst fn get_Algorithm() -> crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag;
            inst fn get_BitStrength() -> i32;
            inst fn get_CreationTime() -> crate::System::DateTime;
            inst fn get_IsEncryptionKey() -> bool;
            inst fn get_IsMasterKey() -> bool;
            inst fn get_KeyId() -> i64;
            inst fn get_PublicKeyPacket() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::PublicKeyPacket>;
            inst fn get_ValidDays() -> i32;
            inst fn get_Version() -> i32;
        }
    }
}
