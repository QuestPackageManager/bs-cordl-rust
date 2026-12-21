use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+LateBoundReflectionDelegateFactory")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "LateBoundReflectionDelegateFactory", feature = "Newtonsoft+Json+Utilities+LateBoundReflectionDelegateFactory")]
    class LateBoundReflectionDelegateFactory: crate::Newtonsoft::Json::Utilities::ReflectionDelegateFactory {
        methods {
            virtual(6) fn CreateDefaultConstructor<T>(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Func_1<T>>;
            virtual(8) fn CreateGet_FieldInfo1<T>(fieldInfo: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::System::Func_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateGet";
            virtual(7) fn CreateGet_PropertyInfo0<T>(propertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>) -> __il::Gc<crate::System::Func_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateGet";
            virtual(4) fn CreateMethodCall<T>(method: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<T, __il::Gc<__il::Il2CppObject>>>;
            virtual(5) fn CreateParameterizedConstructor(method: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            virtual(9) fn CreateSet_FieldInfo0<T>(fieldInfo: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::System::Action_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateSet";
            virtual(10) fn CreateSet_PropertyInfo1<T>(propertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>) -> __il::Gc<crate::System::Action_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateSet";
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::Newtonsoft::Json::Utilities::ReflectionDelegateFactory>;
        }
    }
}
