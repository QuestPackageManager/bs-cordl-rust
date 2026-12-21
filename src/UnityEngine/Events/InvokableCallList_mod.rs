use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+InvokableCallList")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "InvokableCallList", feature = "UnityEngine+Events+InvokableCallList")]
    class InvokableCallList: __il::Il2CppObject {
        fields {
            pub m_PersistentCalls: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::BaseInvokableCall>>>,
            pub m_RuntimeCalls: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::BaseInvokableCall>>>,
            pub m_ExecutingCalls: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::BaseInvokableCall>>>,
            pub m_NeedsUpdate: bool,
        }
        methods {
            inst fn AddListener(call: __il::Gc<crate::UnityEngine::Events::BaseInvokableCall>);
            inst fn AddPersistentInvokableCall(call: __il::Gc<crate::UnityEngine::Events::BaseInvokableCall>);
            inst fn Clear();
            inst fn ClearPersistent();
            ctor fn New();
            inst fn PrepareInvoke() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::BaseInvokableCall>>>;
            inst fn RemoveListener(targetObj: __il::Gc<__il::Il2CppObject>, method: __il::Gc<crate::System::Reflection::MethodInfo>);
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
        }
    }
}
