use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpSignatureGenerator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpSignatureGenerator", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpSignatureGenerator")]
    class PgpSignatureGenerator: __il::Il2CppObject {
        fields {
            pub keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag,
            pub hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag,
            pub privKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>,
            pub sig: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
            pub dig: __il::Gc<crate::Org::BouncyCastle::Crypto::IDigest>,
            pub signatureType: i32,
            pub lastb: u8,
            pub unhashed: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>,
            pub hashed: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>,
        }
        methods {
            inst fn Generate() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>;
            inst fn GenerateCertification_Il2CppString_PgpPublicKey0(id: __il::Gc<__il::Il2CppString>, pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature> = "GenerateCertification";
            inst fn GenerateCertification_PgpPublicKey3(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature> = "GenerateCertification";
            inst fn GenerateCertification_PgpPublicKey_PgpPublicKey2(masterKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature> = "GenerateCertification";
            inst fn GenerateCertification_PgpUserAttributeSubpacketVector_PgpPublicKey1(userAttributes: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpUserAttributeSubpacketVector>, pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature> = "GenerateCertification";
            inst fn GenerateOnePassVersion(isNested: bool) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpOnePassSignature>;
            inst fn GetEncodedPublicKey(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn InitSign_SecureRandom1(sigType: i32, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>, random: __il::Gc<crate::Org::BouncyCastle::Security::SecureRandom>) = "InitSign";
            inst fn InitSign_i32_PgpPrivateKey0(sigType: i32, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPrivateKey>) = "InitSign";
            ctor fn New(keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag);
            inst fn SetHashedSubpackets(hashedPackets: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignatureSubpacketVector>);
            inst fn SetUnhashedSubpackets(unhashedPackets: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignatureSubpacketVector>);
            inst fn UpdateWithIdData(header: i32, idBytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn UpdateWithPublicKey(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>);
            inst fn Update_Il2CppArray1(b: __il::Gc<__il::Il2CppArray<u8>>) = "Update";
            inst fn Update_Il2CppArray_i32_i32_2(b: __il::Gc<__il::Il2CppArray<u8>>, off: i32, len: i32) = "Update";
            inst fn Update_u8_0(b: u8) = "Update";
            inst fn _ctor(keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag) = ".ctor";
            inst fn doCanonicalUpdateByte(b: u8);
            inst fn doUpdateByte(b: u8);
            inst fn doUpdateCRLF();
            inst fn insertSubpacket(packets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, subpacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>;
            inst fn packetPresent(packets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, _cordl_type: crate::Org::BouncyCastle::Bcpg::SignatureSubpacketTag) -> bool;
        }
    }
}
