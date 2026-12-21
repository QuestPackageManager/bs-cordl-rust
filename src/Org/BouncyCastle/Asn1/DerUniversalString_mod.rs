use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerUniversalString")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerUniversalString", feature = "Org+BouncyCastle+Asn1+DerUniversalString")]
    class DerUniversalString: crate::Org::BouncyCastle::Asn1::DerStringBase {
        fields {
            pub str: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerUniversalString> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerUniversalString> = "GetInstance";
            inst fn GetOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn GetString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(str: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(str: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
