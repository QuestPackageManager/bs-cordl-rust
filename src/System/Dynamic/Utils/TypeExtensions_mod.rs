use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Dynamic+Utils+TypeExtensions")]
cordl_type! {
    #[il2cpp("System.Dynamic.Utils", "TypeExtensions", feature = "System+Dynamic+Utils+TypeExtensions")]
    class TypeExtensions: __il::Il2CppObject {
        methods {
            static fn GetAnyStaticMethodValidated(_cordl_type: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>, types: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn GetParametersCached(method: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ParameterInfo>>>;
            static fn GetReturnType(mi: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<crate::System::Type>;
            static fn GetTypeCode(_cordl_type: __il::Gc<crate::System::Type>) -> crate::System::TypeCode;
            static fn MatchesArgumentTypes(mi: __il::Gc<crate::System::Reflection::MethodInfo>, argTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> bool;
        }
    }
}
