use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+ReflectionInfoTypeInfoConverter")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ReflectionInfoTypeInfoConverter", feature = "Zenject+Internal+ReflectionInfoTypeInfoConverter")]
    class ReflectionInfoTypeInfoConverter: __il::Il2CppObject {
        methods {
            static fn ConvertConstructor(injectConstructor: __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectConstructorInfo>, _cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::InjectTypeInfo_InjectConstructorInfo>;
            static fn ConvertField(parentType: __il::Gc<crate::System::Type>, injectField: __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectFieldInfo>) -> __il::Gc<crate::Zenject::InjectTypeInfo_InjectMemberInfo>;
            static fn ConvertMethod(injectMethod: __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectMethodInfo>) -> __il::Gc<crate::Zenject::InjectTypeInfo_InjectMethodInfo>;
            static fn ConvertProperty(parentType: __il::Gc<crate::System::Type>, injectProperty: __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectPropertyInfo>) -> __il::Gc<crate::Zenject::InjectTypeInfo_InjectMemberInfo>;
            static fn GetAllFields(t: __il::Gc<crate::System::Type>, flags: crate::System::Reflection::BindingFlags) -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Reflection::FieldInfo>>>;
            static fn GetOnlyPropertySetter(parentType: __il::Gc<crate::System::Type>, propertyName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::Zenject::ZenMemberSetterMethod>;
            static fn GetSetter(parentType: __il::Gc<crate::System::Type>, memInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::Zenject::ZenMemberSetterMethod>;
            static fn TryCreateActionForMethod(methodInfo: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::Zenject::ZenInjectMethod>;
            static fn TryCreateFactoryMethod(_cordl_type: __il::Gc<crate::System::Type>, reflectionInfo: __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectConstructorInfo>) -> __il::Gc<crate::Zenject::ZenFactoryMethod>;
            static fn TryCreateFactoryMethodCompiledLambdaExpression(_cordl_type: __il::Gc<crate::System::Type>, constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>) -> __il::Gc<crate::Zenject::ZenFactoryMethod>;
            static fn TryGetSetterAsCompiledExpression(parentType: __il::Gc<crate::System::Type>, memInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::Zenject::ZenMemberSetterMethod>;
        }
    }
}
