use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+SigI+NameOrPseudonym")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509.SigI", "NameOrPseudonym", feature = "Org+BouncyCastle+Asn1+X509+SigI+NameOrPseudonym")]
    class NameOrPseudonym: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub pseudonym: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>,
            pub surname: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>,
            pub givenName: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>,
        }
        methods {
            inst fn GetGivenName() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>>>;
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::SigI::NameOrPseudonym>;
            ctor fn New_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DirectoryString0(pseudonym: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>);
            ctor fn New_DirectoryString_Asn1Sequence3(surname: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, givenName: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_Il2CppString2(pseudonym: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence1(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DirectoryString0(pseudonym: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>) = ".ctor";
            inst fn _ctor_DirectoryString_Asn1Sequence3(surname: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>, givenName: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_Il2CppString2(pseudonym: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_Pseudonym() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>;
            inst fn get_Surname() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>;
        }
    }
}
