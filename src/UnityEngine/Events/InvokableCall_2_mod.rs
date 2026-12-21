use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+InvokableCall_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "InvokableCall`2", feature = "UnityEngine+Events+InvokableCall_2")]
    class InvokableCall_2<T1, T2>: crate::UnityEngine::Events::BaseInvokableCall {
        fields {
            pub Delegate: __il::Gc<crate::UnityEngine::Events::UnityAction_2<T1, T2>>,
        }
        methods {
            virtual(5) fn Find(targetObj: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
            virtual(4) fn Invoke_Il2CppArray0(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Invoke";
            inst fn Invoke_T1_T2_1(args0: T1, args1: T2) = "Invoke";
            ctor fn New_Il2CppObject_MethodInfo0(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>);
            ctor fn New_UnityAction_2_1(action: __il::Gc<crate::UnityEngine::Events::UnityAction_2<T1, T2>>);
            inst fn _ctor_Il2CppObject_MethodInfo0(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
            inst fn _ctor_UnityAction_2_1(action: __il::Gc<crate::UnityEngine::Events::UnityAction_2<T1, T2>>) = ".ctor";
            inst fn add_Delegate(value: __il::Gc<crate::UnityEngine::Events::UnityAction_2<T1, T2>>);
            inst fn remove_Delegate(value: __il::Gc<crate::UnityEngine::Events::UnityAction_2<T1, T2>>);
        }
    }
}
