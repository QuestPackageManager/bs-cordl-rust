use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityEvent", feature = "UnityEngine+Events+UnityEvent")]
    class UnityEvent: crate::UnityEngine::Events::UnityEventBase {
        fields {
            pub m_InvokeArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            inst fn AddListener(call: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            virtual(6) fn FindMethod_Impl(name: __il::Gc<__il::Il2CppString>, targetObjType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(7) fn GetDelegate_Il2CppObject_MethodInfo0(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::UnityEngine::Events::BaseInvokableCall> = "GetDelegate";
            static fn GetDelegate_UnityAction1(action: __il::Gc<crate::UnityEngine::Events::UnityAction>) -> __il::Gc<crate::UnityEngine::Events::BaseInvokableCall> = "GetDelegate";
            inst fn Invoke();
            ctor fn New();
            inst fn RemoveListener(call: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            inst fn _ctor() = ".ctor";
        }
    }
}
