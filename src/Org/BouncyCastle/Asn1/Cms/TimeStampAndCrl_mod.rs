use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cms+TimeStampAndCrl")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cms", "TimeStampAndCrl", feature = "Org+BouncyCastle+Asn1+Cms+TimeStampAndCrl")]
    class TimeStampAndCrl: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub timeStamp: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>,
            pub crl: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::TimeStampAndCrl>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_ContentInfo0(timeStamp: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_ContentInfo0(timeStamp: __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>) = ".ctor";
            virtual(7) fn get_Crl() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CertificateList>;
            virtual(6) fn get_TimeStampToken() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cms::ContentInfo>;
        }
    }
}
