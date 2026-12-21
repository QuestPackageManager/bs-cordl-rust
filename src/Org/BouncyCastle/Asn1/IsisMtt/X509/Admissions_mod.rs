use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+X509+Admissions")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.X509", "Admissions", feature = "Org+BouncyCastle+Asn1+IsisMtt+X509+Admissions")]
    class Admissions: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub admissionAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub namingAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority>,
            pub professionInfos: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::Admissions>;
            inst fn GetProfessionInfos() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::ProfessionInfo>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralName_NamingAuthority_Il2CppArray1(admissionAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, namingAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority>, professionInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::ProfessionInfo>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralName_NamingAuthority_Il2CppArray1(admissionAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>, namingAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority>, professionInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::ProfessionInfo>>>) = ".ctor";
            virtual(6) fn get_AdmissionAuthority() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            virtual(7) fn get_NamingAuthority() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority>;
        }
    }
}
