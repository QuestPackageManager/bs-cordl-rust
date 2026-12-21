use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+OperationCanceledException")]
cordl_type! {
    #[il2cpp("System", "OperationCanceledException", feature = "System+OperationCanceledException")]
    class OperationCanceledException: crate::System::SystemException {
        fields {
            pub _cancellationToken: crate::System::Threading::CancellationToken,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(message: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_CancellationToken2(message: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken);
            ctor fn New_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_CancellationToken2(message: __il::Gc<__il::Il2CppString>, token: crate::System::Threading::CancellationToken) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext3(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_CancellationToken() -> crate::System::Threading::CancellationToken;
            inst fn set_CancellationToken(value: crate::System::Threading::CancellationToken);
        }
    }
}
