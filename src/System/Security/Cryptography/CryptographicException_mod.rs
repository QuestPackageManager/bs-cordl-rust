use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Security+Cryptography+CryptographicException")]
cordl_type! {
    #[il2cpp("System.Security.Cryptography", "CryptographicException", feature = "System+Security+Cryptography+CryptographicException")]
    class CryptographicException: crate::System::SystemException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, inner: __il::Gc<crate::System::Exception>);
            ctor fn New_Il2CppString_Il2CppString2(format: __il::Gc<__il::Il2CppString>, insert: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Exception3(message: __il::Gc<__il::Il2CppString>, inner: __il::Gc<crate::System::Exception>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(format: __il::Gc<__il::Il2CppString>, insert: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext4(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
