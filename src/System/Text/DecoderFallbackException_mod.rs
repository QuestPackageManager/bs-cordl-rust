use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+DecoderFallbackException")]
cordl_type! {
    #[il2cpp("System.Text", "DecoderFallbackException", feature = "System+Text+DecoderFallbackException")]
    class DecoderFallbackException: crate::System::ArgumentException {
        fields {
            pub _bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>,
            pub _index: i32,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppArray_i32_1(message: __il::Gc<__il::Il2CppString>, bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>, index: i32);
            ctor fn New_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppArray_i32_1(message: __il::Gc<__il::Il2CppString>, bytesUnknown: __il::Gc<__il::Il2CppArray<u8>>, index: i32) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
