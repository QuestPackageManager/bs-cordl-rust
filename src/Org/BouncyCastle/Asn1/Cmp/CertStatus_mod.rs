use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+CertStatus")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "CertStatus", feature = "Org+BouncyCastle+Asn1+Cmp+CertStatus")]
    class CertStatus: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certHash: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
            pub certReqId: __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>,
            pub statusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertStatus>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray_BigInteger1(certHash: __il::Gc<__il::Il2CppArray<u8>>, certReqId: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
            ctor fn New_Il2CppArray_BigInteger_PkiStatusInfo2(certHash: __il::Gc<__il::Il2CppArray<u8>>, certReqId: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, statusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray_BigInteger1(certHash: __il::Gc<__il::Il2CppArray<u8>>, certReqId: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>) = ".ctor";
            inst fn _ctor_Il2CppArray_BigInteger_PkiStatusInfo2(certHash: __il::Gc<__il::Il2CppArray<u8>>, certReqId: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, statusInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>) = ".ctor";
            virtual(6) fn get_CertHash() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            virtual(7) fn get_CertReqID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerInteger>;
            virtual(8) fn get_StatusInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::PkiStatusInfo>;
        }
    }
}
