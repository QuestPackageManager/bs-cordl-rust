use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+InvokableCall_4")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "InvokableCall`4", feature = "UnityEngine+Events+InvokableCall_4")]
    class InvokableCall_4<T1, T2, T3, T4>: crate::UnityEngine::Events::BaseInvokableCall {
        fields {
            pub Delegate: __il::Gc<crate::UnityEngine::Events::UnityAction_4<T1, T2, T3, T4>>,
        }
        methods {
            virtual(5) fn Find(targetObj: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
            virtual(4) fn Invoke(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            ctor fn New(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>);
            inst fn _ctor(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
        }
    }
}
