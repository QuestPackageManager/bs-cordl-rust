use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+CertResponse")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "CertResponse", feature = "Org+BouncyCastle+Asn1+Cmp+CertResponse")]
    class CertResponse: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub status: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>,
            pub certifiedKeyPair: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertifiedKeyPair>,
            pub rspInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertResponse>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerInteger_PkiStatusInfo1(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, status: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>);
            ctor fn New_DerInteger_PkiStatusInfo_CertifiedKeyPair_Asn1OctetString2(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, status: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>, certifiedKeyPair: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertifiedKeyPair>, rspInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerInteger_PkiStatusInfo1(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, status: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>) = ".ctor";
            inst fn _ctor_DerInteger_PkiStatusInfo_CertifiedKeyPair_Asn1OctetString2(certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>, status: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>, certifiedKeyPair: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertifiedKeyPair>, rspInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            virtual(6) fn get_CertReqID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            virtual(8) fn get_CertifiedKeyPair() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertifiedKeyPair>;
            virtual(7) fn get_Status() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>;
        }
    }
}
