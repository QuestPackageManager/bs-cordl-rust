use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+KeyRecRepContent")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "KeyRecRepContent", feature = "Org+BouncyCastle+Asn1+Cmp+KeyRecRepContent")]
    class KeyRecRepContent: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub status: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>,
            pub newSigCert: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>,
            pub caCerts: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub keyPairHist: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            virtual(8) fn GetCACerts() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::KeyRecRepContent>;
            virtual(9) fn GetKeyPairHist() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertifiedKeyPair>>>;
            ctor fn New(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(7) fn get_NewSigCert() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>;
            virtual(6) fn get_Status() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>;
        }
    }
}
