use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BC+LinkedCertificate")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.BC", "LinkedCertificate", feature = "Org+BouncyCastle+Asn1+BC+LinkedCertificate")]
    class LinkedCertificate: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub mDigest: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>,
            pub mCertLocation: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub mCertIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub mCACerts: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::BC::LinkedCertificate>;
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DigestInfo_GeneralName0(digest: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>, certLocation: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_DigestInfo_GeneralName_X509Name_GeneralNames1(digest: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>, certLocation: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, certIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, caCerts: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DigestInfo_GeneralName0(digest: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>, certLocation: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_DigestInfo_GeneralName_X509Name_GeneralNames1(digest: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>, certLocation: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, certIssuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, caCerts: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>) = ".ctor";
            virtual(9) fn get_CACerts() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            virtual(8) fn get_CertIssuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            virtual(7) fn get_CertLocation() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            virtual(6) fn get_Digest() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::DigestInfo>;
        }
    }
}
