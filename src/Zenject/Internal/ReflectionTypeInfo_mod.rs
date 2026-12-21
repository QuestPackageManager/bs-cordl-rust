use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+ReflectionTypeInfo")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ReflectionTypeInfo", feature = "Zenject+Internal+ReflectionTypeInfo")]
    class ReflectionTypeInfo: __il::Il2CppObject {
        fields {
            pub Type: __il::Gc<crate::System::Type>,
            pub BaseType: __il::Gc<crate::System::Type>,
            pub InjectProperties: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectPropertyInfo>>>,
            pub InjectFields: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectFieldInfo>>>,
            pub InjectConstructor: __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectConstructorInfo>,
            pub InjectMethods: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectMethodInfo>>>,
        }
        types {
            #[cfg(feature = "Zenject+Internal+ReflectionTypeInfo+InjectConstructorInfo")]
            pub InjectConstructorInfo = crate::Zenject::Internal::ReflectionTypeInfo_InjectConstructorInfo;
            #[cfg(feature = "Zenject+Internal+ReflectionTypeInfo+InjectFieldInfo")]
            pub InjectFieldInfo = crate::Zenject::Internal::ReflectionTypeInfo_InjectFieldInfo;
            #[cfg(feature = "Zenject+Internal+ReflectionTypeInfo+InjectMethodInfo")]
            pub InjectMethodInfo = crate::Zenject::Internal::ReflectionTypeInfo_InjectMethodInfo;
            #[cfg(feature = "Zenject+Internal+ReflectionTypeInfo+InjectParameterInfo")]
            pub InjectParameterInfo = crate::Zenject::Internal::ReflectionTypeInfo_InjectParameterInfo;
            #[cfg(feature = "Zenject+Internal+ReflectionTypeInfo+InjectPropertyInfo")]
            pub InjectPropertyInfo = crate::Zenject::Internal::ReflectionTypeInfo_InjectPropertyInfo;
        }
        methods {
            ctor fn New(_cordl_type: __il::Gc<crate::System::Type>, baseType: __il::Gc<crate::System::Type>, injectConstructor: __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectConstructorInfo>, injectMethods: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectMethodInfo>>>, injectFields: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectFieldInfo>>>, injectProperties: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectPropertyInfo>>>);
            inst fn _ctor(_cordl_type: __il::Gc<crate::System::Type>, baseType: __il::Gc<crate::System::Type>, injectConstructor: __il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectConstructorInfo>, injectMethods: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectMethodInfo>>>, injectFields: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectFieldInfo>>>, injectProperties: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectPropertyInfo>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+Internal+ReflectionTypeInfo+InjectConstructorInfo")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ReflectionTypeInfo/InjectConstructorInfo", feature = "Zenject+Internal+ReflectionTypeInfo+InjectConstructorInfo")]
    class ReflectionTypeInfo_InjectConstructorInfo: __il::Il2CppObject {
        fields {
            pub ConstructorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>,
            pub Parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectParameterInfo>>>,
        }
        methods {
            ctor fn New(constructorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>, parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectParameterInfo>>>);
            inst fn _ctor(constructorInfo: __il::Gc<crate::System::Reflection::ConstructorInfo>, parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectParameterInfo>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+Internal+ReflectionTypeInfo+InjectFieldInfo")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ReflectionTypeInfo/InjectFieldInfo", feature = "Zenject+Internal+ReflectionTypeInfo+InjectFieldInfo")]
    class ReflectionTypeInfo_InjectFieldInfo: __il::Il2CppObject {
        fields {
            pub FieldInfo: __il::Gc<crate::System::Reflection::FieldInfo>,
            pub InjectableInfo: __il::Gc<crate::Zenject::InjectableInfo>,
        }
        methods {
            ctor fn New(fieldInfo: __il::Gc<crate::System::Reflection::FieldInfo>, injectableInfo: __il::Gc<crate::Zenject::InjectableInfo>);
            inst fn _ctor(fieldInfo: __il::Gc<crate::System::Reflection::FieldInfo>, injectableInfo: __il::Gc<crate::Zenject::InjectableInfo>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+Internal+ReflectionTypeInfo+InjectMethodInfo")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ReflectionTypeInfo/InjectMethodInfo", feature = "Zenject+Internal+ReflectionTypeInfo+InjectMethodInfo")]
    class ReflectionTypeInfo_InjectMethodInfo: __il::Il2CppObject {
        fields {
            pub MethodInfo: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub Parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectParameterInfo>>>,
        }
        methods {
            ctor fn New(methodInfo: __il::Gc<crate::System::Reflection::MethodInfo>, parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectParameterInfo>>>);
            inst fn _ctor(methodInfo: __il::Gc<crate::System::Reflection::MethodInfo>, parameters: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::Internal::ReflectionTypeInfo_InjectParameterInfo>>>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+Internal+ReflectionTypeInfo+InjectParameterInfo")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ReflectionTypeInfo/InjectParameterInfo", feature = "Zenject+Internal+ReflectionTypeInfo+InjectParameterInfo")]
    class ReflectionTypeInfo_InjectParameterInfo: __il::Il2CppObject {
        fields {
            pub ParameterInfo: __il::Gc<crate::System::Reflection::ParameterInfo>,
            pub InjectableInfo: __il::Gc<crate::Zenject::InjectableInfo>,
        }
        methods {
            ctor fn New(parameterInfo: __il::Gc<crate::System::Reflection::ParameterInfo>, injectableInfo: __il::Gc<crate::Zenject::InjectableInfo>);
            inst fn _ctor(parameterInfo: __il::Gc<crate::System::Reflection::ParameterInfo>, injectableInfo: __il::Gc<crate::Zenject::InjectableInfo>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+Internal+ReflectionTypeInfo+InjectPropertyInfo")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ReflectionTypeInfo/InjectPropertyInfo", feature = "Zenject+Internal+ReflectionTypeInfo+InjectPropertyInfo")]
    class ReflectionTypeInfo_InjectPropertyInfo: __il::Il2CppObject {
        fields {
            pub PropertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>,
            pub InjectableInfo: __il::Gc<crate::Zenject::InjectableInfo>,
        }
        methods {
            ctor fn New(propertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>, injectableInfo: __il::Gc<crate::Zenject::InjectableInfo>);
            inst fn _ctor(propertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>, injectableInfo: __il::Gc<crate::Zenject::InjectableInfo>) = ".ctor";
        }
    }
}
