use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+InvokableCall")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "InvokableCall", feature = "UnityEngine+Events+InvokableCall")]
    class InvokableCall: crate::UnityEngine::Events::BaseInvokableCall {
        fields {
            pub Delegate: __il::Gc<crate::UnityEngine::Events::UnityAction>,
        }
        methods {
            virtual(5) fn Find(targetObj: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>) -> bool;
            inst fn Invoke_1() = "Invoke";
            virtual(4) fn Invoke_Il2CppArray0(args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = "Invoke";
            ctor fn New_Il2CppObject_MethodInfo0(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>);
            ctor fn New_UnityAction1(action: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            inst fn _ctor_Il2CppObject_MethodInfo0(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>) = ".ctor";
            inst fn _ctor_UnityAction1(action: __il::Gc<crate::UnityEngine::Events::UnityAction>) = ".ctor";
            inst fn add_Delegate(value: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            inst fn remove_Delegate(value: __il::Gc<crate::UnityEngine::Events::UnityAction>);
        }
    }
}
