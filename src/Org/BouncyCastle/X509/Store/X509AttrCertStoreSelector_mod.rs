use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+X509+Store+X509AttrCertStoreSelector")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.X509.Store", "X509AttrCertStoreSelector", feature = "Org+BouncyCastle+X509+Store+X509AttrCertStoreSelector")]
    class X509AttrCertStoreSelector: __il::Il2CppObject {
        implements {
            crate::Org::BouncyCastle::X509::Store::IX509Selector,
            crate::System::ICloneable,
        }
        fields {
            pub attributeCert: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>,
            pub attributeCertificateValid: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>,
            pub holder: __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateHolder>,
            pub issuer: __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateIssuer>,
            pub serialNumber: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>,
            pub targetNames: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
            pub targetGroups: __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>,
        }
        methods {
            inst fn AddTargetGroup_GeneralName0(group: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = "AddTargetGroup";
            inst fn AddTargetGroup_Il2CppArray1(name: __il::Gc<__il::Il2CppArray<u8>>) = "AddTargetGroup";
            inst fn AddTargetName_GeneralName0(name: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::GeneralName>) = "AddTargetName";
            inst fn AddTargetName_Il2CppArray1(name: __il::Gc<__il::Il2CppArray<u8>>) = "AddTargetName";
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn ExtractGeneralNames(names: __il::Gc<crate::System::Collections::IEnumerable>) -> __il::Gc<crate::Org::BouncyCastle::Utilities::Collections::ISet>;
            inst fn GetTargetGroups() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn GetTargetNames() -> __il::Gc<crate::System::Collections::IEnumerable>;
            inst fn Match(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            ctor fn New_0();
            ctor fn New_X509AttrCertStoreSelector1(o: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509AttrCertStoreSelector>);
            inst fn SetTargetGroups(names: __il::Gc<crate::System::Collections::IEnumerable>);
            inst fn SetTargetNames(names: __il::Gc<crate::System::Collections::IEnumerable>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_X509AttrCertStoreSelector1(o: __il::Gc<crate::Org::BouncyCastle::X509::Store::X509AttrCertStoreSelector>) = ".ctor";
            inst fn get_AttribueCertificateValid() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>;
            inst fn get_AttributeCert() -> __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>;
            inst fn get_AttributeCertificateValid() -> __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>;
            inst fn get_Holder() -> __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateHolder>;
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateIssuer>;
            inst fn get_SerialNumber() -> __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>;
            inst fn set_AttribueCertificateValid(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>);
            inst fn set_AttributeCert(value: __il::Gc<crate::Org::BouncyCastle::X509::IX509AttributeCertificate>);
            inst fn set_AttributeCertificateValid(value: __il::Gc<crate::Org::BouncyCastle::Utilities::Date::DateTimeObject>);
            inst fn set_Holder(value: __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateHolder>);
            inst fn set_Issuer(value: __il::Gc<crate::Org::BouncyCastle::X509::AttributeCertificateIssuer>);
            inst fn set_SerialNumber(value: __il::Gc<crate::Org::BouncyCastle::Math::BigInteger>);
        }
    }
}
