use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+BerBitString")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "BerBitString", feature = "Org+BouncyCastle+Asn1+BerBitString")]
    class BerBitString: crate::Org::BouncyCastle::Asn1::DerBitString {
        methods {
            virtual(6) fn Encode(derOut: __il::Gc<crate::Org::BouncyCastle::Asn1::DerOutputStream>);
            ctor fn New_Asn1Encodable3(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>);
            ctor fn New_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>);
            ctor fn New_Il2CppArray_i32_0(data: __il::Gc<__il::Il2CppArray<u8>>, padBits: i32);
            ctor fn New_i32_2(namedBits: i32);
            inst fn _ctor_Asn1Encodable3(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = ".ctor";
            inst fn _ctor_Il2CppArray1(data: __il::Gc<__il::Il2CppArray<u8>>) = ".ctor";
            inst fn _ctor_Il2CppArray_i32_0(data: __il::Gc<__il::Il2CppArray<u8>>, padBits: i32) = ".ctor";
            inst fn _ctor_i32_2(namedBits: i32) = ".ctor";
        }
    }
}
