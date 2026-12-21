use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+SigI+PersonalData")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509.SigI", "PersonalData", feature = "Org+BouncyCastle+Asn1+X509+SigI+PersonalData")]
    class PersonalData: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub nameOrPseudonym: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SigI::NameOrPseudonym>,
            pub nameDistinguisher: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub dateOfBirth: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>,
            pub placeOfBirth: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>,
            pub gender: __il::Gc<__il::Il2CppString>,
            pub postalAddress: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SigI::PersonalData>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_NameOrPseudonym_BigInteger_DerGeneralizedTime_DirectoryString_Il2CppString_DirectoryString1(nameOrPseudonym: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SigI::NameOrPseudonym>, nameDistinguisher: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, dateOfBirth: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, placeOfBirth: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, gender: __il::Gc<__il::Il2CppString>, postalAddress: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_NameOrPseudonym_BigInteger_DerGeneralizedTime_DirectoryString_Il2CppString_DirectoryString1(nameOrPseudonym: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SigI::NameOrPseudonym>, nameDistinguisher: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>, dateOfBirth: __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>, placeOfBirth: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, gender: __il::Gc<__il::Il2CppString>, postalAddress: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>) = ".ctor";
            inst fn get_DateOfBirth() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerGeneralizedTime>;
            inst fn get_Gender() -> __il::Gc<__il::Il2CppString>;
            inst fn get_NameDistinguisher() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn get_NameOrPseudonym() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SigI::NameOrPseudonym>;
            inst fn get_PlaceOfBirth() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>;
            inst fn get_PostalAddress() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>;
        }
    }
}
