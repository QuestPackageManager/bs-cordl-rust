use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityEvent_4")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityEvent`4", feature = "UnityEngine+Events+UnityEvent_4")]
    class UnityEvent_4<T0, T1, T2, T3>: crate::UnityEngine::Events::UnityEventBase {
        fields {
            pub m_InvokeArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            virtual(6) fn FindMethod_Impl(name: __il::Gc<__il::Il2CppString>, targetObjType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            virtual(7) fn GetDelegate(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::UnityEngine::Events::BaseInvokableCall>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
