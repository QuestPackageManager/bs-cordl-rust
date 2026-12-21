use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Ocsp+ResponderID")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1.Ocsp", "ResponderID", feature = "Org+BouncyCastle+Asn1+Ocsp+ResponderID")]
    class ResponderID: crate::Org::BouncyCastle::Asn1::Asn1Encodable {
        implements {
            crate::Org::BouncyCastle::Asn1::IAsn1Choice,
        }
        fields {
            pub id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>,
        }
        methods {
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Ocsp::ResponderID> = "GetInstance";
            virtual(6) fn GetKeyHash() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New_Asn1OctetString0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>);
            ctor fn New_X509Name1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>);
            virtual(5) fn ToAsn1Object() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>;
            inst fn _ctor_Asn1OctetString0(id: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString>) = ".ctor";
            inst fn _ctor_X509Name1(id: __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>) = ".ctor";
            virtual(7) fn get_Name() -> __il::Gc<crate::Org::BouncyCastle::Asn1::X509::X509Name>;
        }
    }
}
