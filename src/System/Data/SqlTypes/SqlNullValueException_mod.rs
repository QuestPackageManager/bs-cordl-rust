use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+SqlTypes+SqlNullValueException")]
cordl_type! {
    #[il2cpp("System.Data.SqlTypes", "SqlNullValueException", feature = "System+Data+SqlTypes+SqlNullValueException")]
    class SqlNullValueException: crate::System::Data::SqlTypes::SqlTypeException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext3(si: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, sc: crate::System::Runtime::Serialization::StreamingContext);
            static fn SqlNullValueExceptionSerialization(si: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, sc: crate::System::Runtime::Serialization::StreamingContext) -> __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception2(message: __il::Gc<__il::Il2CppString>, e: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(si: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, sc: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
