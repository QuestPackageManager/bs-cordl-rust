use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+TypeExtensions")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "TypeExtensions", feature = "Newtonsoft+Json+Utilities+TypeExtensions")]
    class TypeExtensions: __il::Il2CppObject {
        methods {
            static fn Assembly(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::Assembly>;
            static fn AssignableToTypeName_ByRefMut0(_cordl_type: __il::Gc<crate::System::Type>, fullTypeName: __il::Gc<__il::Il2CppString>, searchInterfaces: bool, _cordl_match: __il::ByRefMut<__il::Gc<crate::System::Type>>) -> bool = "AssignableToTypeName";
            static fn AssignableToTypeName_Type_Il2CppString__cordl_bool1(_cordl_type: __il::Gc<crate::System::Type>, fullTypeName: __il::Gc<__il::Il2CppString>, searchInterfaces: bool) -> bool = "AssignableToTypeName";
            static fn BaseType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn ContainsGenericParameters(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn ImplementInterface(_cordl_type: __il::Gc<crate::System::Type>, interfaceType: __il::Gc<crate::System::Type>) -> bool;
            static fn IsAbstract(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsClass(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsEnum(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsGenericType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsGenericTypeDefinition(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsInterface(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsPrimitive(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsSealed(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsValueType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsVisible(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn MemberType(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> crate::System::Reflection::MemberTypes;
            static fn Method(d: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
        }
    }
}
