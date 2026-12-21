use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Org+BouncyCastle+Asn1+DerOutputStream")]
cordl_type! {
    #[il2cpp("Org.BouncyCastle.Asn1", "DerOutputStream", feature = "Org+BouncyCastle+Asn1+DerOutputStream")]
    class DerOutputStream: crate::Org::BouncyCastle::Utilities::IO::FilterStream {
        methods {
            ctor fn New(os: __il::Gc<crate::System::IO::Stream>);
            inst fn WriteEncoded_Il2CppArray0(tag: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>) = "WriteEncoded";
            inst fn WriteEncoded_Il2CppArray_i32_i32_2(tag: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>, offset: i32, length: i32) = "WriteEncoded";
            inst fn WriteEncoded_i32_Il2CppArray3(flags: i32, tagNo: i32, bytes: __il::Gc<__il::Il2CppArray<u8>>) = "WriteEncoded";
            inst fn WriteEncoded_u8_Il2CppArray1(tag: i32, first: u8, bytes: __il::Gc<__il::Il2CppArray<u8>>) = "WriteEncoded";
            inst fn WriteLength(length: i32);
            inst fn WriteNull();
            virtual(43) fn WriteObject_Asn1Encodable1(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Encodable>) = "WriteObject";
            virtual(44) fn WriteObject_Asn1Object2(obj: __il::Gc<crate::Org::BouncyCastle::Asn1::Asn1Object>) = "WriteObject";
            virtual(42) fn WriteObject_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) = "WriteObject";
            inst fn WriteTag(flags: i32, tagNo: i32);
            inst fn _ctor(os: __il::Gc<crate::System::IO::Stream>) = ".ctor";
        }
    }
}
