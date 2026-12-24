use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+Asn1OctetString")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "Asn1OctetString", feature = "Org+BouncyCastle+Asn1+Asn1OctetString")]
    class Asn1OctetString: crate::Org::BouncyCastle::Asn1::Asn1Object, contract = Asn1OctetString_Methods {
        implements {
            crate::Org::BouncyCastle::Asn1::Asn1OctetStringParser,
            crate::Org::BouncyCastle::Asn1::IAsn1Convertible,
        }
        fields {
            pub str: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            static fn GetInstance_Asn1TaggedObject__cordl_bool0(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString> = "GetInstance";
            static fn GetInstance_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetString> = "GetInstance";
            inst fn GetOctetStream() -> __il::Gc<crate::System::IO::Stream>;
            virtual(10) fn GetOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            ctor fn New(str: __il::Gc<__il::Il2CppArray<u8>>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(str: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_Parser() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1OctetStringParser>;
        }
    }
}
