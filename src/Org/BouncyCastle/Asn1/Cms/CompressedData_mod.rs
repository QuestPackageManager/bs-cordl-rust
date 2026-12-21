use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+CompressedData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "CompressedData", feature = "Org+BouncyCastle+Asn1+Cms+CompressedData")]
    class CompressedData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub compressionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub encapContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(ato: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::CompressedData> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::CompressedData> = "GetInstance";
            ctor fn New_AlgorithmIdentifier_ContentInfo0(compressionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encapContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_AlgorithmIdentifier_ContentInfo0(compressionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>, encapContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn get_CompressionAlgorithmIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_EncapContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
