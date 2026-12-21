use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+DeletedRowInaccessibleException")]
cordl_type! {
    #[il2cpp("System.Data", "DeletedRowInaccessibleException", feature = "System+Data+DeletedRowInaccessibleException")]
    class DeletedRowInaccessibleException: crate::System::Data::DataException {
        methods {
            ctor fn New_1();
            ctor fn New_Il2CppString2(s: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString2(s: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext0(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
