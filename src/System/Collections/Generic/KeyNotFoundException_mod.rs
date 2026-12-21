use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+KeyNotFoundException")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "KeyNotFoundException", feature = "System+Collections+Generic+KeyNotFoundException")]
    class KeyNotFoundException: crate::System::SystemException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
