use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+InvokableCall_3")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "InvokableCall`3", feature = "UnityEngine+Events+InvokableCall_3")]
    class InvokableCall_3<T1, T2, T3>: crate::UnityEngine::Events::BaseInvokableCall {
        fields {
            pub Delegate: __il::Gc<crate::UnityEngine::Events::UnityAction_3<T1, T2, T3>>,
        }
        methods {
            virtual(5) fn Find(targetObj: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
            virtual(4) fn Invoke_Il2CppArray0(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Invoke";
            inst fn Invoke_T1_T2_T3_1(args0: T1, args1: T2, args2: T3) = "Invoke";
            ctor fn New(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>);
            inst fn _ctor(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
        }
    }
}
