use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+SignedDataParser")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "SignedDataParser", feature = "Org+BouncyCastle+Asn1+Cms+SignedDataParser")]
    class SignedDataParser: __il::Il2CppObject {
        fields {
            pub _seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>,
            pub _version: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub _nextObject: __il::Gc<__il::Il2CppObject>,
            pub _certsCalled: bool,
            pub _crlsCalled: bool,
        }
        methods {
            inst fn GetCertificates() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            inst fn GetCrls() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            inst fn GetDigestAlgorithms() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            inst fn GetEncapContentInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfoParser>;
            static fn GetInstance(o: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::SignedDataParser>;
            inst fn GetSignerInfos() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SetParser>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>);
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1SequenceParser>) = ".ctor";
            inst fn get_Version() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
        }
    }
}
