use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+X509+NamingAuthority")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.X509", "NamingAuthority", feature = "Org+BouncyCastle+Asn1+IsisMtt+X509+NamingAuthority")]
    class NamingAuthority: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub namingAuthorityID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub namingAuthorityUrl: __il::Gc<__il::Il2CppString>,
            pub namingAuthorityText: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::NamingAuthority> = "GetInstance";
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_Il2CppString_DirectoryString1(namingAuthorityID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, namingAuthorityUrl: __il::Gc<__il::Il2CppString>, namingAuthorityText: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Il2CppString_DirectoryString1(namingAuthorityID: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, namingAuthorityUrl: __il::Gc<__il::Il2CppString>, namingAuthorityText: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>) = ".ctor";
            virtual(6) fn get_NamingAuthorityID() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
            virtual(7) fn get_NamingAuthorityText() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>;
            virtual(8) fn get_NamingAuthorityUrl() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
