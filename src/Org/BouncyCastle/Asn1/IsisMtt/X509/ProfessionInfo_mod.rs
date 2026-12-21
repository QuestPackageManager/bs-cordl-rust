use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+X509+ProfessionInfo")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.X509", "ProfessionInfo", feature = "Org+BouncyCastle+Asn1+IsisMtt+X509+ProfessionInfo")]
    class ProfessionInfo: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub namingAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority>,
            pub professionItems: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub professionOids: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
            pub registrationNumber: __il::Gc<__il::Il2CppString>,
            pub addProfessionInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::ProfessionInfo>;
            virtual(8) fn GetProfessionItems() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>>>;
            virtual(9) fn GetProfessionOids() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_NamingAuthority_Il2CppArray_Il2CppArray_Il2CppString_Asn1OctetString1(namingAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority>, professionItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>>>, professionOids: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>>>, registrationNumber: __il::Gc<__il::Il2CppString>, addProfessionInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_NamingAuthority_Il2CppArray_Il2CppArray_Il2CppString_Asn1OctetString1(namingAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority>, professionItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>>>, professionOids: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>>>, registrationNumber: __il::Gc<__il::Il2CppString>, addProfessionInfo: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            virtual(6) fn get_AddProfessionInfo() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>;
            virtual(7) fn get_NamingAuthority() -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority>;
            virtual(10) fn get_RegistrationNumber() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
