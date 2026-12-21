use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+PersistentCall")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "PersistentCall", feature = "UnityEngine+Events+PersistentCall")]
    class PersistentCall: __il::Il2CppObject {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub m_Target: __il::Gc<crate::UnityEngine::Object>,
            pub m_TargetAssemblyTypeName: __il::Gc<__il::Il2CppString>,
            pub m_MethodName: __il::Gc<__il::Il2CppString>,
            pub m_Mode: crate::UnityEngine::Events::PersistentListenerMode,
            pub m_Arguments: __il::Gc<crate::UnityEngine::Events::ArgumentCache>,
            pub m_CallState: crate::UnityEngine::Events::UnityEventCallState,
        }
        methods {
            static fn GetObjectCall(target: __il::Gc<crate::UnityEngine::Object>, method: __il::Gc<crate::System::Reflection::MethodInfo>, arguments: __il::Gc<crate::UnityEngine::Events::ArgumentCache>) -> __il::Gc<crate::UnityEngine::Events::BaseInvokableCall>;
            inst fn GetRuntimeCall(theEvent: __il::Gc<crate::UnityEngine::Events::UnityEventBase>) -> __il::Gc<crate::UnityEngine::Events::BaseInvokableCall>;
            inst fn IsValid() -> bool;
            ctor fn New();
            inst fn OnAfterDeserialize();
            inst fn OnBeforeSerialize();
            inst fn _ctor() = ".ctor";
            inst fn get_arguments() -> __il::Gc<crate::UnityEngine::Events::ArgumentCache>;
            inst fn get_methodName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_mode() -> crate::UnityEngine::Events::PersistentListenerMode;
            inst fn get_target() -> __il::Gc<crate::UnityEngine::Object>;
            inst fn get_targetAssemblyTypeName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
