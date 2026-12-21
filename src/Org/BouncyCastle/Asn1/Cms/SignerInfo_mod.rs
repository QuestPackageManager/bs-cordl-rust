use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+SignerInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "SignerInfo", feature = "Org+BouncyCastle+Asn1+Cms+SignerInfo")]
    class SignerInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub sid: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>,
            pub digAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub authenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
            pub digEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub encryptedDigest: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub unauthenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerInfo>;
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_SignerIdentifier_AlgorithmIdentifier_Asn1Set_AlgorithmIdentifier_Asn1OctetString_Asn1Set0(sid: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, digAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, authenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, digEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encryptedDigest: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, unauthenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>);
            ctor fn New_SignerIdentifier_AlgorithmIdentifier_Attributes_AlgorithmIdentifier_Asn1OctetString_Attributes1(sid: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, digAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, authenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>, digEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encryptedDigest: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, unauthenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_SignerIdentifier_AlgorithmIdentifier_Asn1Set_AlgorithmIdentifier_Asn1OctetString_Asn1Set0(sid: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, digAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, authenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>, digEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encryptedDigest: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, unauthenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>) = ".ctor";
            inst fn _ctor_SignerIdentifier_AlgorithmIdentifier_Attributes_AlgorithmIdentifier_Asn1OctetString_Attributes1(sid: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>, digAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, authenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>, digEncryptionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encryptedDigest: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>, unauthenticatedAttributes: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::Attributes>) = ".ctor";
            inst fn get_AuthenticatedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_DigestAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_DigestEncryptionAlgorithm() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_EncryptedDigest() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            inst fn get_SignerID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignerIdentifier>;
            inst fn get_UnauthenticatedAttributes() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Set>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
