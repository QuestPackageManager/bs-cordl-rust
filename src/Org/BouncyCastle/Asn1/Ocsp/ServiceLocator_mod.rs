use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+ServiceLocator")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "ServiceLocator", feature = "Org+BouncyCastle+Asn1+Ocsp+ServiceLocator")]
    class ServiceLocator: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        fields {
            pub issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>,
            pub locator: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, explicitly: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ServiceLocator> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ServiceLocator> = "GetInstance";
            ctor fn New_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>);
            ctor fn New_X509Name0(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            ctor fn New_X509Name_Asn1Object1(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, locator: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1Sequence2(seq: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Sequence>) = ".ctor";
            inst fn _ctor_X509Name0(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) = ".ctor";
            inst fn _ctor_X509Name_Asn1Object1(issuer: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>, locator: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = ".ctor";
            inst fn get_Issuer() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
            inst fn get_Locator() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
        }
    }
}
