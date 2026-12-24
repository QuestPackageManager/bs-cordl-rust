use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+Utilities+ReflectionDelegateFactory")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json.Utilities", "ReflectionDelegateFactory", feature = "Newtonsoft+Json+Utilities+ReflectionDelegateFactory")]
    class ReflectionDelegateFactory: __il::Il2CppObject, contract = ReflectionDelegateFactory_Methods {
        methods {
            abstract(6) fn CreateDefaultConstructor<T>(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Func_1<T>>;
            abstract(8) fn CreateGet_FieldInfo2<T>(fieldInfo: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::System::Func_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateGet";
            inst fn CreateGet_MemberInfo0<T>(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Func_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateGet";
            abstract(7) fn CreateGet_PropertyInfo1<T>(propertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>) -> __il::Gc<crate::System::Func_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateGet";
            abstract(4) fn CreateMethodCall<T>(method: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<crate::Newtonsoft::Json::Utilities::MethodCall_2<T, __il::Gc<__il::Il2CppObject>>>;
            abstract(5) fn CreateParameterizedConstructor(method: __il::Gc<crate::System::Reflection::MethodBase>) -> __il::Gc<crate::Newtonsoft::Json::Serialization::ObjectConstructor_1<__il::Gc<__il::Il2CppObject>>>;
            abstract(9) fn CreateSet_FieldInfo1<T>(fieldInfo: __il::Gc<crate::System::Reflection::FieldInfo>) -> __il::Gc<crate::System::Action_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateSet";
            inst fn CreateSet_MemberInfo0<T>(memberInfo: __il::Gc<crate::System::Reflection::MemberInfo>) -> __il::Gc<crate::System::Action_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateSet";
            abstract(10) fn CreateSet_PropertyInfo2<T>(propertyInfo: __il::Gc<crate::System::Reflection::PropertyInfo>) -> __il::Gc<crate::System::Action_2<T, __il::Gc<__il::Il2CppObject>>> = "CreateSet";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
