use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AttCertValidityPeriod")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AttCertValidityPeriod", feature = "Org+BouncyCastle+Asn1+X509+AttCertValidityPeriod")]
    class AttCertValidityPeriod: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub notBeforeTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub notAfterTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertValidityPeriod> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AttCertValidityPeriod> = "GetInstance";
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerGeneralizedTime_DerGeneralizedTime1(notBeforeTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, notAfterTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerGeneralizedTime_DerGeneralizedTime1(notBeforeTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, notAfterTime: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>) = ".ctor";
            inst fn get_NotAfterTime() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            inst fn get_NotBeforeTime() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
        }
    }
}
