use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Cmp+RevDetails")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Cmp", "RevDetails", feature = "Org+BouncyCastle+Asn1+Cmp+RevDetails")]
    class RevDetails: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub certDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>,
            pub crlEntryDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Cmp::RevDetails>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_CertTemplate1(certDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>);
            ctor fn New_CertTemplate_X509Extensions2(certDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>, crlEntryDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_CertTemplate1(certDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>) = ".ctor";
            inst fn _ctor_CertTemplate_X509Extensions2(certDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>, crlEntryDetails: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) = ".ctor";
            virtual(6) fn get_CertDetails() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Crmf::CertTemplate>;
            virtual(7) fn get_CrlEntryDetails() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>;
        }
    }
}
