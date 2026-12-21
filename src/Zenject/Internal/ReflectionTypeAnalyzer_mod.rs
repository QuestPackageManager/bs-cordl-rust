use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+ReflectionTypeAnalyzer")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ReflectionTypeAnalyzer", feature = "Zenject+Internal+ReflectionTypeAnalyzer")]
    class ReflectionTypeAnalyzer: __il::Il2CppObject {
        methods {
            static fn AddCustomInjectAttribute_0<T>() = "AddCustomInjectAttribute";
            static fn AddCustomInjectAttribute_Type1(_cordl_type: __il::Gc<crate::System::Type>) = "AddCustomInjectAttribute";
            static fn CreateInjectableInfoForParam(parentType: __il::Gc<crate::System::Type>, paramInfo: __il::Gc<crate::System::Reflection::ParameterInfo>) -> __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectParameterInfo>;
            static fn GetConstructorInfo(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectConstructorInfo>;
            static fn GetFieldInfos(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectFieldInfo>>>;
            static fn GetInjectableInfoForMember(parentType: __il::Gc<crate::System::Type>, memInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::Zenject::InjectableInfo>;
            static fn GetMethodInfos(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectMethodInfo>>>;
            static fn GetPropertyInfos(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectPropertyInfo>>>;
            static fn GetReflectionInfo(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo>;
            static fn NoDomainReloadInit();
            static fn TryGetInjectConstructor(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::ConstructorInfo>;
        }
    }
}
