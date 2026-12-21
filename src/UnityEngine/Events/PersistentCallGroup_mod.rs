use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Events+PersistentCallGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.Events", "PersistentCallGroup", feature = "UnityEngine+Events+PersistentCallGroup")]
    class PersistentCallGroup: __il::Il2CppObject {
        fields {
            pub m_Calls: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Events::PersistentCall>>>,
        }
        methods {
            inst fn Initialize(invokableList: __il::Gc<crate::UnityEngine::Events::InvokableCallList>, unityEventBase: __il::Gc<crate::UnityEngine::Events::UnityEventBase>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
