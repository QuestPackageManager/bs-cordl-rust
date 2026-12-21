use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+OpenPgp+PgpOnePassSignature")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg.OpenPgp", "PgpOnePassSignature", feature = "Org+BouncyCastle+Bcpg+OpenPgp+PgpOnePassSignature")]
    class PgpOnePassSignature: __il::Il2CppObject {
        fields {
            pub sigPack: __il::Gc<crate::Org::BouncyCastle::Bcpg::OnePassSignaturePacket>,
            pub signatureType: i32,
            pub sig: __il::Gc<crate::Org::BouncyCastle::Crypto::ISigner>,
            pub lastb: u8,
        }
        methods {
            static fn Cast(packet: __il::Gc<crate::Org::BouncyCastle::Bcpg::Packet>) -> __il::Gc<crate::Org::BouncyCastle::Bcpg::OnePassSignaturePacket>;
            inst fn Encode(outStr: __il::Gc<crate::System::IO::Stream>);
            inst fn GetEncoded() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn InitVerify(pubKey: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpPublicKey>);
            ctor fn New_BcpgInputStream0(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_OnePassSignaturePacket1(sigPack: __il::Gc<crate::Org::BouncyCastle::Bcpg::OnePassSignaturePacket>);
            inst fn Update_Il2CppArray1(bytes: __il::Gc<__il::Il2CppArray<u8>>) = "Update";
            inst fn Update_Il2CppArray_i32_i32_2(bytes: __il::Gc<__il::Il2CppArray<u8>>, off: i32, length: i32) = "Update";
            inst fn Update_u8_0(b: u8) = "Update";
            inst fn Verify(pgpSig: __il::Gc<crate::Org::BouncyCastle::Bcpg::OpenPgp::PgpSignature>) -> bool;
            inst fn _ctor_BcpgInputStream0(bcpgInput: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_OnePassSignaturePacket1(sigPack: __il::Gc<crate::Org::BouncyCastle::Bcpg::OnePassSignaturePacket>) = ".ctor";
            inst fn doCanonicalUpdateByte(b: u8);
            inst fn doUpdateCRLF();
            inst fn get_HashAlgorithm() -> crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag;
            inst fn get_KeyAlgorithm() -> crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag;
            inst fn get_KeyId() -> i64;
            inst fn get_SignatureType() -> i32;
        }
    }
}
