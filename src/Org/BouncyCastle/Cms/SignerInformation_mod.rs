use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+SignerInformation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "SignerInformation", feature = "Org+BouncyCastle+Cms+SignerInformation")]
    class SignerInformation: __il::Il2CppObject {
        fields {
            pub sid: __il::Gc<crate::Org::BouncyCastle::Cms::SignerID>,
            pub info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerInfo>,
            pub digestAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub encryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub signedAttributeSet: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub unsignedAttributeSet: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>,
            pub signature: __il::Gc<__il::Il2CppArray<u8>>,
            pub contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub digestCalculator: __il::Gc<crate::Org::BouncyCastle::Cms::IDigestCalculator>,
            pub resultDigest: __il::Gc<__il::Il2CppArray<u8>>,
            pub signedAttributeTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>,
            pub unsignedAttributeTable: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>,
            pub isCounterSignature: bool,
        }
        methods {
            static fn AddCounterSigners(signerInformation: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>, counterSigners: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>;
            inst fn DerDecode(encoding: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>;
            inst fn DoVerify(key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool;
            inst fn GetContentDigest() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetCounterSignatures() -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformationStore>;
            inst fn GetEncodedSignedAttributes() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetSignature() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetSigningTime() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Time>;
            inst fn GetSingleValuedSignedAttribute(attrOID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, printableName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn IsNull(o: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) -> bool;
            ctor fn New_SignerInfo_DerObjectIdentifier_CmsProcessable_IDigestCalculator0(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerInfo>, contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, digestCalculator: __il::Gc<crate::Org::BouncyCastle::Cms::IDigestCalculator>);
            ctor fn New_SignerInformation1(baseInfo: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>);
            static fn ReplaceUnsignedAttributes(signerInformation: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>, unsignedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>) -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>;
            inst fn ToSignerInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerInfo>;
            inst fn VerifyDigest(digest: __il::Gc<__il::Il2CppArray<u8>>, key: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>, signature: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            inst fn Verify_AsymmetricKeyParameter0(pubKey: __il::Gc<crate::Org::BouncyCastle::Crypto::AsymmetricKeyParameter>) -> bool = "Verify";
            inst fn Verify_X509Certificate1(cert: __il::Gc<crate::Org::BouncyCastle::X509::X509Certificate>) -> bool = "Verify";
            inst fn _ctor_SignerInfo_DerObjectIdentifier_CmsProcessable_IDigestCalculator0(info: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerInfo>, contentType: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, content: __il::Gc<crate::Org::BouncyCastle::Cms::CmsProcessable>, digestCalculator: __il::Gc<crate::Org::BouncyCastle::Cms::IDigestCalculator>) = ".ctor";
            inst fn _ctor_SignerInformation1(baseInfo: __il::Gc<crate::Org::BouncyCastle::Cms::SignerInformation>) = ".ctor";
            inst fn get_ContentType() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            inst fn get_DigestAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_DigestAlgParams() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn get_DigestAlgorithmID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_EncryptionAlgOid() -> __il::Gc<__il::Il2CppString>;
            inst fn get_EncryptionAlgParams() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn get_EncryptionAlgorithmID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_IsCounterSignature() -> bool;
            inst fn get_SignedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            inst fn get_SignerID() -> __il::Gc<crate::Org::BouncyCastle::Cms::SignerID>;
            inst fn get_UnsignedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::AttributeTable>;
            inst fn get_Version() -> i32;
        }
    }
}
