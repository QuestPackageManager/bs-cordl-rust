use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+Latin1Encoding")]
cordl_type! {
    #[il2cpp("System.Text", "Latin1Encoding", feature = "System+Text+Latin1Encoding")]
    class Latin1Encoding: crate::System::Text::EncodingNLS {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        methods {
            virtual(37) fn GetBestFitUnicodeToBytesData() -> __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>;
            virtual(14) fn GetByteCount(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, encoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32;
            virtual(20) fn GetBytes(chars: __il::Gc<__il::Il2CppObject>, charCount: i32, bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, encoder: __il::Gc<crate::System::Text::EncoderNLS>) -> i32;
            virtual(24) fn GetCharCount(bytes: __il::Gc<__il::Il2CppObject>, count: i32, decoder: __il::Gc<crate::System::Text::DecoderNLS>) -> i32;
            virtual(28) fn GetChars(bytes: __il::Gc<__il::Il2CppObject>, byteCount: i32, chars: __il::Gc<__il::Il2CppObject>, charCount: i32, decoder: __il::Gc<crate::System::Text::DecoderNLS>) -> i32;
            virtual(33) fn GetMaxByteCount(charCount: i32) -> i32;
            virtual(34) fn GetMaxCharCount(byteCount: i32) -> i32;
            ctor fn New_0();
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
