use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+X509+AdmissionSyntax")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.X509", "AdmissionSyntax", feature = "Org+BouncyCastle+Asn1+IsisMtt+X509+AdmissionSyntax")]
    class AdmissionSyntax: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub admissionAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub contentsOfAdmissions: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            virtual(7) fn GetContentsOfAdmissions() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::Admissions>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::AdmissionSyntax>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralName_Asn1Sequence1(admissionAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, contentsOfAdmissions: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralName_Asn1Sequence1(admissionAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, contentsOfAdmissions: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            virtual(6) fn get_AdmissionAuthority() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
        }
    }
}
