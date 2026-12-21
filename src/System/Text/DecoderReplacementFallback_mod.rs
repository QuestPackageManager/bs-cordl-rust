use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+DecoderReplacementFallback")]
cordl_type! {
    #[il2cpp("System.Text", "DecoderReplacementFallback", feature = "System+Text+DecoderReplacementFallback")]
    class DecoderReplacementFallback: crate::System::Text::DecoderFallback {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _strDefault: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(4) fn CreateFallbackBuffer() -> __il::Gc<crate::System::Text::DecoderFallbackBuffer>;
            virtual(0) fn Equals(value: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New_0();
            ctor fn New_Il2CppString2(replacement: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString2(replacement: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext1(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_DefaultString() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_MaxCharCount() -> i32;
        }
    }
}
