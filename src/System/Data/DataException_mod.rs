use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DataException")]
cordl_type! {
    #[il2cpp("System.Data", "DataException", feature = "System+Data+DataException")]
    class DataException: crate::System::SystemException {
        methods {
            ctor fn New_1();
            ctor fn New_Il2CppString2(s: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception3(s: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>);
            ctor fn New_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString2(s: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception3(s: __il::Gc<__il::Il2CppString>, innerException: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
