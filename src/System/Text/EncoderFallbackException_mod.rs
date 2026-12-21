use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+EncoderFallbackException")]
cordl_type! {
    #[il2cpp("System.Text", "EncoderFallbackException", feature = "System+Text+EncoderFallbackException")]
    class EncoderFallbackException: crate::System::ArgumentException {
        fields {
            pub _charUnknown: u16,
            pub _charUnknownHigh: u16,
            pub _charUnknownLow: u16,
            pub _index: i32,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString__cordl_char__cordl_char_i32_2(message: __il::Gc<__il::Il2CppString>, charUnknownHigh: char, charUnknownLow: char, index: i32);
            ctor fn New_Il2CppString__cordl_char_i32_1(message: __il::Gc<__il::Il2CppString>, charUnknown: char, index: i32);
            ctor fn New_SerializationInfo_StreamingContext3(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString__cordl_char__cordl_char_i32_2(message: __il::Gc<__il::Il2CppString>, charUnknownHigh: char, charUnknownLow: char, index: i32) = ".ctor";
            inst fn _ctor_Il2CppString__cordl_char_i32_1(message: __il::Gc<__il::Il2CppString>, charUnknown: char, index: i32) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
