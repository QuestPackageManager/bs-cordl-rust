use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+X509+ProcurationSyntax")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.X509", "ProcurationSyntax", feature = "Org+BouncyCastle+Asn1+IsisMtt+X509+ProcurationSyntax")]
    class ProcurationSyntax: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub country: __il::Gc<__il::Il2CppString>,
            pub typeOfSubstitution: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>,
            pub thirdPerson: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>,
            pub certRef: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::ProcurationSyntax>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppString_DirectoryString_GeneralName2(country: __il::Gc<__il::Il2CppString>, typeOfSubstitution: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, thirdPerson: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>);
            ctor fn New_Il2CppString_DirectoryString_IssuerSerial1(country: __il::Gc<__il::Il2CppString>, typeOfSubstitution: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, certRef: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppString_DirectoryString_GeneralName2(country: __il::Gc<__il::Il2CppString>, typeOfSubstitution: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, thirdPerson: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = ".ctor";
            inst fn _ctor_Il2CppString_DirectoryString_IssuerSerial1(country: __il::Gc<__il::Il2CppString>, typeOfSubstitution: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, certRef: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>) = ".ctor";
            virtual(9) fn get_CertRef() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::IssuerSerial>;
            virtual(6) fn get_Country() -> __il::Gc<__il::Il2CppString>;
            virtual(8) fn get_ThirdPerson() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>;
            virtual(7) fn get_TypeOfSubstitution() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>;
        }
    }
}
