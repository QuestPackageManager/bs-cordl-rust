use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Globalization+CultureNotFoundException")]
cordl_type! {
    #[il2cpp("System.Globalization", "CultureNotFoundException", feature = "System+Globalization+CultureNotFoundException")]
    class CultureNotFoundException: crate::System::ArgumentException {
        fields {
            pub _invalidCultureName: __il::Gc<__il::Il2CppString>,
            pub _invalidCultureId: crate::System::Nullable_1<i32>,
        }
        methods {
            virtual(10) fn GetObjectData(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppString1(paramName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>);
            ctor fn New_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString1(paramName: __il::Gc<__il::Il2CppString>, message: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_SerializationInfo_StreamingContext2(info: __il::Gc<crate::System::Runtime::Serialization::SerializationInfo>, context: crate::System::Runtime::Serialization::StreamingContext) = ".ctor";
            static fn get_DefaultMessage() -> __il::Gc<__il::Il2CppString>;
            inst fn get_FormatedInvalidCultureId() -> __il::Gc<__il::Il2CppString>;
            virtual(12) fn get_InvalidCultureId() -> crate::System::Nullable_1<i32>;
            virtual(13) fn get_InvalidCultureName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_Message() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
