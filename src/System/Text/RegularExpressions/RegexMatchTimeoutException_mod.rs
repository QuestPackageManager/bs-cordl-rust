use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+RegexMatchTimeoutException")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "RegexMatchTimeoutException", feature = "System+Text+RegularExpressions+RegexMatchTimeoutException")]
    class RegexMatchTimeoutException: crate::System::TimeoutException {
        implements {
            crate::System::Runtime::Serialization::ISerializable,
        }
        fields {
            pub _Input_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _Pattern_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _MatchTimeout_k__BackingField: crate::System::TimeSpan,
        }
        methods {
            ctor fn New_1();
            ctor fn New_Il2CppString_Il2CppString_TimeSpan0(regexInput: __il::Gc<__il::Il2CppString>, regexPattern: __il::Gc<__il::Il2CppString>, matchTimeout: crate::System::TimeSpan);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn System_Runtime_Serialization_ISerializable_GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = "System.Runtime.Serialization.ISerializable.GetObjectData";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString_TimeSpan0(regexInput: __il::Gc<__il::Il2CppString>, regexPattern: __il::Gc<__il::Il2CppString>, matchTimeout: crate::System::TimeSpan) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            inst fn get_Input() -> __il::Gc<__il::Il2CppString>;
            inst fn get_MatchTimeout() -> crate::System::TimeSpan;
            inst fn get_Pattern() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
