use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityEvent_2")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityEvent`2", feature = "UnityEngine+Events+UnityEvent_2")]
    class UnityEvent_2<T0, T1>: crate::UnityEngine::Events::UnityEventBase {
        fields {
            pub m_InvokeArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn AddListener(call: __il::Gc<crate::UnityEngine::Events::UnityAction_2<T0, T1>>);
            virtual(6) fn FindMethod_Impl(name: __il::Gc<__il::Il2CppString>, targetObjType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(7) fn GetDelegate_Il2CppObject_MethodInfo0(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::UnityEngine::Events::BaseInvokableCall> = "GetDelegate";
            static fn GetDelegate_UnityAction_2_1(action: __il::Gc<crate::UnityEngine::Events::UnityAction_2<T0, T1>>) -> __il::Gc<crate::UnityEngine::Events::BaseInvokableCall> = "GetDelegate";
            inst fn Invoke(arg0: T0, arg1: T1);
            ctor fn New();
            inst fn RemoveListener(call: __il::Gc<crate::UnityEngine::Events::UnityAction_2<T0, T1>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
