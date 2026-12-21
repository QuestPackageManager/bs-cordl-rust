use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Esf+SignerLocation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Esf", "SignerLocation", feature = "Org+BouncyCastle+Asn1+Esf+SignerLocation")]
    class SignerLocation: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub countryName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>,
            pub localityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>,
            pub postalAddress: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Esf::SignerLocation>;
            inst fn GetPostal() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerUtf8String_DerUtf8String_Asn1Sequence3(countryName: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>, localityName: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>, postalAddress: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DirectoryString_DirectoryString_Asn1Sequence1(countryName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, localityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, postalAddress: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DirectoryString_DirectoryString_Il2CppArray2(countryName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, localityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, postalAddress: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerUtf8String_DerUtf8String_Asn1Sequence3(countryName: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>, localityName: __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>, postalAddress: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DirectoryString_DirectoryString_Asn1Sequence1(countryName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, localityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, postalAddress: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DirectoryString_DirectoryString_Il2CppArray2(countryName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, localityName: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, postalAddress: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>>>) = ".ctor";
            inst fn get_Country() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>;
            inst fn get_CountryName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>;
            inst fn get_Locality() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>;
            inst fn get_LocalityName() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerUtf8String>;
            inst fn get_PostalAddress() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>;
        }
    }
}
