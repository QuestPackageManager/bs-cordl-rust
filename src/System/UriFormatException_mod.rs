use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+UriFormatException")]
cordl_type! {
    #[il2cpp("System", "UriFormatException", feature = "System+UriFormatException")]
    class UriFormatException: crate::System::FormatException {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(textString: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(textString: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext3(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(textString: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(textString: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(serializationInfo: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, streamingContext: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
