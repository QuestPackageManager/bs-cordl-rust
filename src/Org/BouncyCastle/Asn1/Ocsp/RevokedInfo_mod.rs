use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+RevokedInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "RevokedInfo", feature = "Org+BouncyCastle+Asn1+Ocsp+RevokedInfo")]
    class RevokedInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub revocationTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub revocationReason: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlReason>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::RevokedInfo> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::RevokedInfo> = "GetInstance";
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerGeneralizedTime0(revocationTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>);
            ctor fn New_DerGeneralizedTime_CrlReason1(revocationTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, revocationReason: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlReason>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerGeneralizedTime0(revocationTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>) = ".ctor";
            inst fn _ctor_DerGeneralizedTime_CrlReason1(revocationTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, revocationReason: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlReason>) = ".ctor";
            inst fn get_RevocationReason() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::CrlReason>;
            inst fn get_RevocationTime() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
        }
    }
}
