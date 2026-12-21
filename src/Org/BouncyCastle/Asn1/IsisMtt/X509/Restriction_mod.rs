use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+IsisMtt+X509+Restriction")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.IsisMtt.X509", "Restriction", feature = "Org+BouncyCastle+Asn1+IsisMtt+X509+Restriction")]
    class Restriction: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub restriction: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>,
        }
        methods {
            static fn GetInstance(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::IsisMtt::X509::Restriction>;
            ctor fn New_DirectoryString0(restriction: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>);
            ctor fn New_Il2CppString1(restriction: __il::Gc<__il::Il2CppString>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_DirectoryString0(restriction: __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>) = ".ctor";
            inst fn _ctor_Il2CppString1(restriction: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(6) fn get_RestrictionString() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X500::DirectoryString>;
        }
    }
}
