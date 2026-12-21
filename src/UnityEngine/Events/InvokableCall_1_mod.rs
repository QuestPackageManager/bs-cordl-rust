use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+InvokableCall_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "InvokableCall`1", feature = "UnityEngine+Events+InvokableCall_1")]
    class InvokableCall_1<T1>: crate::UnityEngine::Events::BaseInvokableCall {
        fields {
            pub Delegate: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T1>>,
        }
        methods {
            virtual(5) fn Find(targetObj: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
            virtual(4) fn Invoke_Il2CppArray0(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Invoke";
            virtual(6) fn Invoke_T1_1(args0: T1) = "Invoke";
            ctor fn New_Il2CppObject_MethodInfo0(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>);
            ctor fn New_UnityAction_1_1(action: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T1>>);
            inst fn _ctor_Il2CppObject_MethodInfo0(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
            inst fn _ctor_UnityAction_1_1(action: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T1>>) = ".ctor";
            inst fn add_Delegate(value: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T1>>);
            inst fn remove_Delegate(value: __il::Gc<crate::UnityEngine::Events::UnityAction_1<T1>>);
        }
    }
}
