use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+SingleResponse")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "SingleResponse", feature = "Org+BouncyCastle+Asn1+Ocsp+SingleResponse")]
    class SingleResponse: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID>,
            pub certStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertStatus>,
            pub thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub singleExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::SingleResponse> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::SingleResponse> = "GetInstance";
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_CertID_CertStatus_DerGeneralizedTime_DerGeneralizedTime_X509Extensions0(certID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertStatus>, thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, singleExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_CertID_CertStatus_DerGeneralizedTime_DerGeneralizedTime_X509Extensions0(certID: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID>, certStatus: __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertStatus>, thisUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, nextUpdate: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, singleExtensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            inst fn get_CertId() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertID>;
            inst fn get_CertStatus() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::CertStatus>;
            inst fn get_NextUpdate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            inst fn get_SingleExtensions() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
            inst fn get_ThisUpdate() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
        }
    }
}
