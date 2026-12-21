use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+CodeInterpreter")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "CodeInterpreter", feature = "System+Runtime+Serialization+CodeInterpreter")]
    class CodeInterpreter: __il::Il2CppObject {
        methods {
            static fn CanConvert(typeCode: crate::System::TypeCode) -> bool;
            static fn ConvertValue(arg: __il::Gc<__il::Il2CppObject>, source: __il::Gc<crate::System::Type>, target: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instance: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            static fn InternalConvert(arg: __il::Gc<__il::Il2CppObject>, source: __il::Gc<crate::System::Type>, target: __il::Gc<crate::System::Type>, isAddress: bool) -> __il::Gc<__il::Il2CppObject>;
            static fn SetMember(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>, instance: __il::Gc<__il::Il2CppObject>, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
