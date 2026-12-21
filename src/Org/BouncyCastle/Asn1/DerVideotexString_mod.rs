use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerVideotexString")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerVideotexString", feature = "Org+BouncyCastle+Asn1+DerVideotexString")]
    class DerVideotexString: crate::Org::BouncyCastle::Asn1::DerStringBase {
        fields {
            pub mString: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerVideotexString> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerVideotexString> = "GetInstance";
            inst fn GetOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn GetString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(encoding: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(encoding: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
        }
    }
}
