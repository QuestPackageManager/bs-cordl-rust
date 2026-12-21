use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+CompressedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "CompressedDataParser", feature = "Org+BouncyCastle+Asn1+Cms+CompressedDataParser")]
    class CompressedDataParser: __il::Il2CppObject {
        fields {
            pub _version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub _compressionAlgorithm: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>,
            pub _encapContentInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfoParser>,
        }
        methods {
            inst fn GetEncapContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfoParser>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>);
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>) = ".ctor";
            inst fn get_CompressionAlgorithmIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AlgorithmIdentifier>;
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
