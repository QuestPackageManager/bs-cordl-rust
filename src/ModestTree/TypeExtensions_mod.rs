use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+TypeExtensions")]
cordl_type! {
    #[il2cpp("ModestTree", "TypeExtensions", feature = "ModestTree+TypeExtensions")]
    class TypeExtensions: __il::Il2CppObject {
        methods {
            static fn AllAttributes_MemberInfo0<T>(provider: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>> = "AllAttributes";
            static fn AllAttributes_MemberInfo_Il2CppArray1(provider: __il::Gc<crate::System::Reflection::MemberInfo>, attributeTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>> = "AllAttributes";
            static fn AllAttributes_ParameterInfo2<T>(provider: __il::Gc<crate::System::Reflection::ParameterInfo>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<T>> = "AllAttributes";
            static fn AllAttributes_ParameterInfo_Il2CppArray3(provider: __il::Gc<crate::System::Reflection::ParameterInfo>, attributeTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Attribute>>> = "AllAttributes";
            static fn BaseType(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Type>;
            static fn Constructors(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::ConstructorInfo>>>;
            static fn ContainsGenericParameters(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn DeclaredInstanceFields(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::FieldInfo>>>;
            static fn DeclaredInstanceMethods(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::MethodInfo>>>;
            static fn DeclaredInstanceProperties(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Reflection::PropertyInfo>>>;
            static fn DerivesFromOrEqual_Type0<T>(a: __il::Gc<crate::System::Type>) -> bool = "DerivesFromOrEqual";
            static fn DerivesFromOrEqual_Type1(a: __il::Gc<crate::System::Type>, b: __il::Gc<crate::System::Type>) -> bool = "DerivesFromOrEqual";
            static fn DerivesFrom_Type0<T>(a: __il::Gc<crate::System::Type>) -> bool = "DerivesFrom";
            static fn DerivesFrom_Type1(a: __il::Gc<crate::System::Type>, b: __il::Gc<crate::System::Type>) -> bool = "DerivesFrom";
            static fn GenericArguments(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            static fn GetAttribute<T>(provider: __il::Gc<crate::System::Reflection::MemberInfo>) -> T;
            static fn GetDefaultValue(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetParentTypes(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Type>>>;
            static fn HasAttribute_MemberInfo1<T>(provider: __il::Gc<crate::System::Reflection::MemberInfo>) -> bool = "HasAttribute";
            static fn HasAttribute_MemberInfo_Il2CppArray0(provider: __il::Gc<crate::System::Reflection::MemberInfo>, attributeTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> bool = "HasAttribute";
            static fn HasAttribute_ParameterInfo3<T>(provider: __il::Gc<crate::System::Reflection::ParameterInfo>) -> bool = "HasAttribute";
            static fn HasAttribute_ParameterInfo_Il2CppArray2(provider: __il::Gc<crate::System::Reflection::ParameterInfo>, attributeTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> bool = "HasAttribute";
            static fn Interfaces(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>;
            static fn IsAbstract(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsAssignableToGenericType(givenType: __il::Gc<crate::System::Type>, genericType: __il::Gc<crate::System::Type>) -> bool;
            static fn IsClosedGenericType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsEnum(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsGenericType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsGenericTypeDefinition(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsInterface(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsOpenGenericType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsPrimitive(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsSealed(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn IsValueType(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
            static fn Method(del: __il::Gc<crate::System::Delegate>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            static fn NoDomainReloadInit();
            static fn TryGetAttribute<T>(provider: __il::Gc<crate::System::Reflection::MemberInfo>) -> T;
        }
    }
}
