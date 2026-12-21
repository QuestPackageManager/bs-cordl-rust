use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerBitString")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerBitString", feature = "Org+BouncyCastle+Asn1+DerBitString")]
    class DerBitString: crate::Org::BouncyCastle::Asn1::DerStringBase {
        fields {
            pub mData: __il::Gc<__il::Il2CppArray<u8>>,
            pub mPadBits: i32,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            static fn FromAsn1Octets(octets: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString>;
            virtual(12) fn GetBytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetInstance_Asn1TaggedObject__cordl_bool1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1TaggedObject>, isExplicit: bool) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString> = "GetInstance";
            static fn GetInstance_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Org::BouncyCastle::Asn1::DerBitString> = "GetInstance";
            virtual(11) fn GetOctets() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(10) fn GetString() -> __il::Gc<__il::Il2CppString>;
            ctor fn New_Asn1Encodable3(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_0(data: __il::Gc<__il::Il2CppArray<u8>>, padBits: i32);
            ctor fn New_i32_2(namedBits: i32);
            inst fn _ctor_Asn1Encodable3(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_0(data: __il::Gc<__il::Il2CppArray<u8>>, padBits: i32) = ".ctor";
            inst fn _ctor_i32_2(namedBits: i32) = ".ctor";
            virtual(14) fn get_IntValue() -> i32;
            virtual(13) fn get_PadBits() -> i32;
        }
    }
}
