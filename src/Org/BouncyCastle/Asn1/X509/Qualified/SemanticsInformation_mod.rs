use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+X509+Qualified+SemanticsInformation")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.X509.Qualified", "SemanticsInformation", feature = "Org+BouncyCastle+Asn1+X509+Qualified+SemanticsInformation")]
    class SemanticsInformation: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub semanticsIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>,
            pub nameRegistrationAuthorities: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::Qualified::SemanticsInformation>;
            inst fn GetNameRegistrationAuthorities() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>;
            ctor fn New_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_DerObjectIdentifier2(semanticsIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>);
            ctor fn New_DerObjectIdentifier_Il2CppArray1(semanticsIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, generalNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>);
            ctor fn New_Il2CppArray3(generalNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence0(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier2(semanticsIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>) = ".ctor";
            inst fn _ctor_DerObjectIdentifier_Il2CppArray1(semanticsIdentifier: __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>, generalNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>) = ".ctor";
            inst fn _ctor_Il2CppArray3(generalNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>>>) = ".ctor";
            inst fn get_SemanticsIdentifier() -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerObjectIdentifier>;
        }
    }
}
