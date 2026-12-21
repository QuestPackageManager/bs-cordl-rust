use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+Design+CheckoutException")]
cordl_type! {
    #[il2cpp("System.ComponentModel.Design", "CheckoutException", feature = "System+ComponentModel+Design+CheckoutException")]
    class CheckoutException: crate::System::Runtime::InteropServices::ExternalException {
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString_i32_1(message: __il::Gc<__il::Il2CppString>, errorCode: i32);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_i32_1(message: __il::Gc<__il::Il2CppString>, errorCode: i32) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
        }
    }
}
