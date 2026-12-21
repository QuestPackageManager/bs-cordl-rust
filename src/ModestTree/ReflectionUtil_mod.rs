use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+ReflectionUtil")]
cordl_type! {
    #[il2cpp("ModestTree", "ReflectionUtil", feature = "ModestTree+ReflectionUtil")]
    class ReflectionUtil: __il::Il2CppObject {
        methods {
            static fn CreateArray(elementType: __il::Gc<crate::System::Type>, instances: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::Array>;
            static fn CreateGenericList(elementType: __il::Gc<crate::System::Type>, instances: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<crate::System::Collections::IList>;
            static fn ToDebugString_Action1(action: __il::Gc<crate::System::Action>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Action_1_2<TParam1>(action: __il::Gc<crate::System::Action_1<TParam1>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Action_2_3<TParam1, TParam2>(action: __il::Gc<crate::System::Action_2<TParam1, TParam2>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Action_3_4<TParam1, TParam2, TParam3>(action: __il::Gc<crate::System::Action_3<TParam1, TParam2, TParam3>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Action_4_5<TParam1, TParam2, TParam3, TParam4>(action: __il::Gc<crate::System::Action_4<TParam1, TParam2, TParam3, TParam4>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Action_5_6<TParam1, TParam2, TParam3, TParam4, TParam5>(action: __il::Gc<crate::System::Action_5<TParam1, TParam2, TParam3, TParam4, TParam5>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Action_6_7<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>(action: __il::Gc<crate::System::Action_6<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Func_1_8<TParam1>(func: __il::Gc<crate::System::Func_1<TParam1>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Func_2_9<TParam1, TParam2>(func: __il::Gc<crate::System::Func_2<TParam1, TParam2>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Func_3_10<TParam1, TParam2, TParam3>(func: __il::Gc<crate::System::Func_3<TParam1, TParam2, TParam3>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_Func_4_11<TParam1, TParam2, TParam3, TParam4>(func: __il::Gc<crate::System::Func_4<TParam1, TParam2, TParam3, TParam4>>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
            static fn ToDebugString_MethodInfo0(method: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<__il::Il2CppString> = "ToDebugString";
        }
    }
}
