use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+UnityEventBase")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "UnityEventBase", feature = "UnityEngine+Events+UnityEventBase")]
    class UnityEventBase: __il::Il2CppObject, contract = UnityEventBase_Methods {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_Calls: __il::Gc<crate::UnityEngine::Events::InvokableCallList>,
            pub m_PersistentCalls: __il::Gc<crate::UnityEngine::Events::PersistentCallGroup>,
            pub m_CallsDirty: bool,
        }
        methods {
            inst fn AddCall(call: __il::Gc<crate::UnityEngine::Events::BaseInvokableCall>);
            inst fn DirtyPersistentCalls();
            inst fn FindMethod_Il2CppString_Type_PersistentListenerMode_Type1(name: __il::Gc<__il::Il2CppString>, listenerType: __il::Gc<crate::System::Type>, mode: crate::UnityEngine::Events::PersistentListenerMode, argumentType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo> = "FindMethod";
            abstract(6) fn FindMethod_Impl(name: __il::Gc<__il::Il2CppString>, targetObjType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            inst fn FindMethod_PersistentCall0(call: __il::Gc<crate::UnityEngine::Events::PersistentCall>) -> __il::Gc<crate::System::Reflection::MethodInfo> = "FindMethod";
            inst fn GetCallsCount() -> i32;
            abstract(7) fn GetDelegate(target: __il::Gc<__il::Il2CppObject>, theFunction: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::UnityEngine::Events::BaseInvokableCall>;
            static fn GetValidMethodInfo(objectType: __il::Gc<crate::System::Type>, functionName: __il::Gc<__il::Il2CppString>, argumentTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Type>>>) -> __il::Gc<crate::System::Reflection::MethodInfo>;
            ctor fn New();
            inst fn PrepareInvoke() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::BaseInvokableCall>>>;
            inst fn RebuildPersistentCallsIfNeeded();
            inst fn RemoveAllListeners();
            inst fn RemoveListener(targetObj: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _ctor() = ".ctor";
        }
    }
}
