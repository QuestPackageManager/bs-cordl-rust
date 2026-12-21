use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Bcpg+SignaturePacket")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Bcpg", "SignaturePacket", feature = "Org+BouncyCastle+Bcpg+SignaturePacket")]
    class SignaturePacket: crate::Org::BouncyCastle::Bcpg::ContainedPacket {
        fields {
            pub version: i32,
            pub signatureType: i32,
            pub creationTime: i64,
            pub keyId: i64,
            pub keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag,
            pub hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag,
            pub signature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>,
            pub fingerprint: __il::Gc<__il::Il2CppArray<u8>>,
            pub hashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>,
            pub unhashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>,
            pub signatureEncoding: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(4) fn Encode(bcpgOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>);
            static fn EncodeLengthAndData(pOut: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgOutputStream>, data: __il::Gc<__il::Il2CppArray<u8>>);
            static fn GetEncodedSubpackets(ps: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetHashedSubPackets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>;
            inst fn GetSignature() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>;
            inst fn GetSignatureBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetSignatureTrailer() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetUnhashedSubPackets() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>;
            ctor fn New_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>);
            ctor fn New_i32_i32_i64_PublicKeyAlgorithmTag_HashAlgorithmTag_Il2CppArray_Il2CppArray_Il2CppArray_Il2CppArray3(version: i32, signatureType: i32, keyId: i64, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, hashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, unhashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, fingerprint: __il::Gc<__il::Il2CppArray<u8>>, signature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>);
            ctor fn New_i32_i32_i64_PublicKeyAlgorithmTag_HashAlgorithmTag_i64_Il2CppArray_Il2CppArray2(version: i32, signatureType: i32, keyId: i64, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, creationTime: i64, fingerprint: __il::Gc<__il::Il2CppArray<u8>>, signature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>);
            ctor fn New_i32_i64_PublicKeyAlgorithmTag_HashAlgorithmTag_Il2CppArray_Il2CppArray_Il2CppArray_Il2CppArray1(signatureType: i32, keyId: i64, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, hashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, unhashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, fingerprint: __il::Gc<__il::Il2CppArray<u8>>, signature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>);
            inst fn _ctor_BcpgInputStream0(bcpgIn: __il::Gc<crate::Org::BouncyCastle::Bcpg::BcpgInputStream>) = ".ctor";
            inst fn _ctor_i32_i32_i64_PublicKeyAlgorithmTag_HashAlgorithmTag_Il2CppArray_Il2CppArray_Il2CppArray_Il2CppArray3(version: i32, signatureType: i32, keyId: i64, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, hashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, unhashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, fingerprint: __il::Gc<__il::Il2CppArray<u8>>, signature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>) = ".ctor";
            inst fn _ctor_i32_i32_i64_PublicKeyAlgorithmTag_HashAlgorithmTag_i64_Il2CppArray_Il2CppArray2(version: i32, signatureType: i32, keyId: i64, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, creationTime: i64, fingerprint: __il::Gc<__il::Il2CppArray<u8>>, signature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>) = ".ctor";
            inst fn _ctor_i32_i64_PublicKeyAlgorithmTag_HashAlgorithmTag_Il2CppArray_Il2CppArray_Il2CppArray_Il2CppArray1(signatureType: i32, keyId: i64, keyAlgorithm: crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag, hashAlgorithm: crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag, hashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, unhashedData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::SignatureSubpacket>>>, fingerprint: __il::Gc<__il::Il2CppArray<u8>>, signature: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Bcpg::MPInteger>>>) = ".ctor";
            inst fn get_CreationTime() -> i64;
            inst fn get_HashAlgorithm() -> crate::Org::BouncyCastle::Bcpg::HashAlgorithmTag;
            inst fn get_KeyAlgorithm() -> crate::Org::BouncyCastle::Bcpg::PublicKeyAlgorithmTag;
            inst fn get_KeyId() -> i64;
            inst fn get_SignatureType() -> i32;
            inst fn get_Version() -> i32;
            inst fn setCreationTime();
        }
    }
}
