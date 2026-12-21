use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerApplicationSpecific")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerApplicationSpecific", feature = "Org+BouncyCastle+Asn1+DerApplicationSpecific")]
    class DerApplicationSpecific: crate::Org::BouncyCastle::Asn1::Asn1Object {
        fields {
            pub isConstructed: bool,
            pub tag: i32,
            pub octets: __il::Gc<__il::Il2CppArray<u8>>,
        }
        methods {
            virtual(7) fn Asn1Equals(asn1Object: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) -> bool;
            virtual(8) fn Asn1GetHashCode() -> i32;
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            inst fn GetContents() -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn GetLengthOfHeader(data: __il::Gc<__il::Il2CppArray<u8>>) -> i32;
            inst fn GetObject_0() -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object> = "GetObject";
            inst fn GetObject_i32_1(derTagNo: i32) -> __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object> = "GetObject";
            inst fn IsConstructed() -> bool;
            ctor fn New__cordl_bool_i32_Asn1Encodable3(isExplicit: bool, tag: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New__cordl_bool_i32_Il2CppArray0(isConstructed: bool, tag: i32, octets: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_i32_Asn1Encodable2(tag: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_i32_Asn1EncodableVector4(tagNo: i32, vec: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>);
            ctor fn New_i32_Il2CppArray1(tag: i32, octets: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn ReplaceTagNumber(newTag: i32, input: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor__cordl_bool_i32_Asn1Encodable3(isExplicit: bool, tag: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor__cordl_bool_i32_Il2CppArray0(isConstructed: bool, tag: i32, octets: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_i32_Asn1Encodable2(tag: i32, obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_i32_Asn1EncodableVector4(tagNo: i32, vec: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1EncodableVector>) = ".ctor";
            inst fn _ctor_i32_Il2CppArray1(tag: i32, octets: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn get_ApplicationTag() -> i32;
        }
    }
}
