use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IO+FileNotFoundException")]
cordl_type! {
    #[il2cpp("System.IO", "FileNotFoundException", feature = "System+IO+FileNotFoundException")]
    class FileNotFoundException: crate::System::IO::IOException {
        fields {
            pub _FileName_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _FusionLog_k__BackingField: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString2(message: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn SetMessageField();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(message: __il::Gc<__il::Il2CppString>, fileName: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_FileName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FusionLog() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
