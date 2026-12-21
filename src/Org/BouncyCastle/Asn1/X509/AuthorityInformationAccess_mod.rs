use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+AuthorityInformationAccess")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509", "AuthorityInformationAccess", feature = "Org+BouncyCastle+Asn1+X509+AuthorityInformationAccess")]
    class AuthorityInformationAccess: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub descriptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::AccessDescription>>>,
        }
        methods {
            static fn Copy(descriptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::AccessDescription>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::AccessDescription>>>;
            static fn FromExtensions(extensions: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Extensions>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AuthorityInformationAccess>;
            inst fn GetAccessDescriptions() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::AccessDescription>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AuthorityInformationAccess>;
            ctor fn New_AccessDescription1(description: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AccessDescription>);
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier_GeneralName3(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, location: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_Il2CppArray2(descriptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::AccessDescription>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_AccessDescription1(description: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::AccessDescription>) = ".ctor";
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_GeneralName3(oid: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, location: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_Il2CppArray2(descriptions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::AccessDescription>>>) = ".ctor";
        }
    }
}
