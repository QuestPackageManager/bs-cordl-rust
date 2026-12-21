use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpSignature")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpSignature", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpSignature")]
    class PgpSignature: __il::Il2CppObject {
        fields {
            pub sigPck: __il::Gc<crate::Org::BouncyCastle::Bcpg::SignaturePacket>,
            pub signatureType: i32,
            pub trustPck: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>,
            pub sig: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
            pub lastb: u8,
        }
        consts {
            BinaryDocument: i32 = 0i32;
            CanonicalTextDocument: i32 = 1i32;
            CasualCertification: i32 = 18i32;
            CertificationRevocation: i32 = 48i32;
            DefaultCertification: i32 = 16i32;
            DirectKey: i32 = 31i32;
            KeyRevocation: i32 = 32i32;
            NoCertification: i32 = 17i32;
            PositiveCertification: i32 = 19i32;
            PrimaryKeyBinding: i32 = 25i32;
            StandAlone: i32 = 2i32;
            SubkeyBinding: i32 = 24i32;
            SubkeyRevocation: i32 = 40i32;
            Timestamp: i32 = 64i32;
        }
        methods {
            static fn Cast(packet: __il::Gc<crate::Org::BouncyCastle::Bcpg::Packet>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::SignaturePacket>;
            inst fn Encode(outStream: __il::Gc<crate::System::IO::Stream>);
            inst fn GetCreationTime() -> crate::System::DateTime;
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetEncodedPublicKey(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetHashedSubPackets() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignatureSubpacketVector>;
            inst fn GetSig();
            inst fn GetSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetSignatureTrailer() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetUnhashedSubPackets() -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignatureSubpacketVector>;
            inst fn InitVerify(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>);
            inst fn IsCertification_0() -> bool = "IsCertification";
            static fn IsCertification_i32_1(signatureType: i32) -> bool = "IsCertification";
            ctor fn New_BcpgInputStream0(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_SignaturePacket1(sigPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::SignaturePacket>);
            ctor fn New_SignaturePacket_TrustPacket2(sigPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::SignaturePacket>, trustPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>);
            inst fn UpdateWithIdData(header: i32, idBytes: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn UpdateWithPublicKey(key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>);
            inst fn Update_Il2CppArray1(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "Update";
            inst fn Update_Il2CppArray_i32_i32_2(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32) = "Update";
            inst fn Update_u8_0(b: u8) = "Update";
            inst fn Verify() -> bool;
            inst fn VerifyCertification_Il2CppString_PgpPublicKey1(id: __il::Gc<__il::Il2CppString>, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> bool = "VerifyCertification";
            inst fn VerifyCertification_PgpPublicKey3(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> bool = "VerifyCertification";
            inst fn VerifyCertification_PgpPublicKey_PgpPublicKey2(masterKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>, pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> bool = "VerifyCertification";
            inst fn VerifyCertification_PgpUserAttributeSubpacketVector_PgpPublicKey0(userAttributes: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpUserAttributeSubpacketVector>, key: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>) -> bool = "VerifyCertification";
            inst fn _ctor_BcpgInputStream0(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_SignaturePacket1(sigPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::SignaturePacket>) = ".ctor";
            inst fn _ctor_SignaturePacket_TrustPacket2(sigPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::SignaturePacket>, trustPacket: __il::Gc<crate::Org::BouncyCastle::Bcpg::TrustPacket>) = ".ctor";
            inst fn createSubpacketVector(pcks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignatureSubpacketVector>;
            inst fn doCanonicalUpdateByte(b: u8);
            inst fn doUpdateCRLF();
            inst fn get_CreationTime() -> crate::System::DateTime;
            inst fn get_HasSubpackets() -> bool;
            inst fn get_HashAlgorithm() -> crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag;
            inst fn get_KeyAlgorithm() -> crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag;
            inst fn get_KeyId() -> i64;
            inst fn get_SignatureType() -> i32;
            inst fn get_Version() -> i32;
        }
    }
}
