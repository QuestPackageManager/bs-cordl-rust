use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+Base64Decoder")]
cordl_type! {
    #[il2cpp("System.Xml", "Base64Decoder", feature = "System+Xml+Base64Decoder")]
    class Base64Decoder: crate::System::Xml::IncrementalReadDecoder {
        fields {
            pub buffer: __il::Gc<__il::Il2CppArray<u8>>,
            pub startIndex: i32,
            pub curIndex: i32,
            pub endIndex: i32,
            pub bits: i32,
            pub bitsFilled: i32,
        }
        methods {
            static fn ConstructMapBase64() -> __il::Gc<__il::Il2CppArray<u8>>;
            virtual(7) fn Decode_Il2CppArray_i32_i32_0(chars: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startPos: i32, len: i32) -> i32 = "Decode";
            inst fn Decode_Il2CppObject_Il2CppObject_Il2CppObject_Il2CppObject_ByRefMut_ByRefMut2(pChars: __il::Gc<__il::Il2CppObject>, pCharsEndPos: __il::Gc<__il::Il2CppObject>, pBytes: __il::Gc<__il::Il2CppObject>, pBytesEndPos: __il::Gc<__il::Il2CppObject>, charsDecoded: __il::ByRefMut<i32>, bytesDecoded: __il::ByRefMut<i32>) = "Decode";
            virtual(8) fn Decode_Il2CppString_i32_i32_1(str: __il::Gc<__il::Il2CppString>, startPos: i32, len: i32) -> i32 = "Decode";
            ctor fn New();
            virtual(9) fn Reset();
            virtual(6) fn SetNextOutputBuffer(buffer: __il::Gc<crate::System::Array>, index: i32, count: i32);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_DecodedCount() -> i32;
            virtual(5) fn get_IsFull() -> bool;
        }
    }
}
