use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+RoleSyntax")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "RoleSyntax", feature = "Org+BouncyCastle+Asn1+X509+RoleSyntax")]
    class RoleSyntax: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub roleAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>,
            pub roleName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::RoleSyntax>;
            inst fn GetRoleAuthorityAsString() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn GetRoleNameAsString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_GeneralName1(roleName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_GeneralNames_GeneralName0(roleAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, roleName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_Il2CppString2(roleName: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Asn1Sequence3(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_GeneralName1(roleName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_GeneralNames_GeneralName0(roleAuthority: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>, roleName: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_Il2CppString2(roleName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_RoleAuthority() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralNames>;
            inst fn get_RoleName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
        }
    }
}
