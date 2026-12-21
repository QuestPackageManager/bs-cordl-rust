use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+CertRepMessage")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "CertRepMessage", feature = "Org+BouncyCastle+Asn1+Cmp+CertRepMessage")]
    class CertRepMessage: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub caPubs: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub response: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            virtual(6) fn GetCAPubs() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertRepMessage>;
            virtual(7) fn GetResponse() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertResponse>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppArray_Il2CppArray1(caPubs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>>>, response: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertResponse>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppArray_Il2CppArray1(caPubs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CmpCertificate>>>, response: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::CertResponse>>>) = ".ctor";
        }
    }
}
