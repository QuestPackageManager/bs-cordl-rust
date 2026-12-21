use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerIA5String")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerIA5String", feature = "Org+BouncyCastle+Asn1+DerIA5String")]
    class DerIA5String: crate::Org::BouncyCastle::Asn1::DerStringBase {
        fields {
            pub str: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerIA5String> = "GetInstance";
            inst fn GetOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn GetString() -> __il::Gc<__il::Il2CppString>;
            static fn IsIA5String(str: __il::Gc<__il::Il2CppString>) -> bool;
            ctor fn New_Il2CppArray0(str: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppString1(str: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString__cordl_bool2(str: __il::Gc<__il::Il2CppString>, validate: bool);
            inst fn _ctor_Il2CppArray0(str: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppString1(str: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_bool2(str: __il::Gc<__il::Il2CppString>, validate: bool) = ".ctor";
        }
    }
}
