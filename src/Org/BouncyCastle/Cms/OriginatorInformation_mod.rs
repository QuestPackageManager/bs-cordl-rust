use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Cms+OriginatorInformation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Cms", "OriginatorInformation", feature = "Org+BouncyCastle+Cms+OriginatorInformation")]
    class OriginatorInformation: __il::Il2CppObject {
        fields {
            pub originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>,
        }
        methods {
            virtual(4) fn GetCertificates() -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            virtual(5) fn GetCrls() -> __il::Gc<crate::Org::BouncyCastle::X509::Store::IX509Store>;
            ctor fn New(originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>);
            virtual(6) fn ToAsn1Structure() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>;
            inst fn _ctor(originatorInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::OriginatorInfo>) = ".ctor";
        }
    }
}
