use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerBoolean")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerBoolean", feature = "Org+BouncyCastle+Asn1+DerBoolean")]
    class DerBoolean: crate::Org::BouncyCastle::Asn1::Asn1Object {
        fields {
            pub value: u8,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn FromOctetString(value: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool2(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean> = "GetInstance";
            static fn GetInstance__cordl_bool1(value: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBoolean> = "GetInstance";
            ctor fn New_Il2CppArray0(val: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New__cordl_bool1(value: bool);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_Il2CppArray0(val: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor__cordl_bool1(value: bool) = ".ctor";
            inst fn get_IsTrue() -> bool;
        }
    }
}
