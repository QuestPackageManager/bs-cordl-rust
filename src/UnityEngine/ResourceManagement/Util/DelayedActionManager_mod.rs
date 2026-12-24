use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Util+DelayedActionManager")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "DelayedActionManager", feature = "UnityEngine+ResourceManagement+Util+DelayedActionManager")]
    class DelayedActionManager: crate::UnityEngine::ResourceManagement::Util::ComponentSingleton_1<__il::Gc<crate::UnityEngine::ResourceManagement::Util::DelayedActionManager>>, marker = UnityObject {
        fields {
            pub m_Actions: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::ResourceManagement::Util::DelayedActionManager_DelegateInfo>>>>,
            pub m_DelayedActions: __il::Gc<crate::System::Collections::Generic::LinkedList_1<crate::UnityEngine::ResourceManagement::Util::DelayedActionManager_DelegateInfo>>,
            pub m_NodeCache: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::System::Collections::Generic::LinkedListNode_1<crate::UnityEngine::ResourceManagement::Util::DelayedActionManager_DelegateInfo>>>>,
            pub m_CollectionIndex: i32,
            pub m_DestroyOnCompletion: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+ResourceManagement+Util+DelayedActionManager+DelegateInfo")]
            pub DelegateInfo = crate::UnityEngine::ResourceManagement::Util::DelayedActionManager_DelegateInfo;
        }
        methods {
            static fn AddAction(action: __il::Gc<crate::System::Delegate>, delay: f32, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            inst fn AddActionInternal(action: __il::Gc<crate::System::Delegate>, delay: f32, parameters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>);
            static fn Clear();
            inst fn DestroyWhenComplete();
            inst fn GetNode(del: __il::ByRefMut<crate::UnityEngine::ResourceManagement::Util::DelayedActionManager_DelegateInfo>) -> __il::Gc<crate::System::Collections::Generic::LinkedListNode_1<crate::UnityEngine::ResourceManagement::Util::DelayedActionManager_DelegateInfo>>;
            inst fn InternalLateUpdate(t: f32);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnApplicationQuit();
            static fn Wait(timeout: f32, timeAdvanceAmount: f32) -> bool;
            inst fn _ctor() = ".ctor";
            static fn get_IsActive() -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+ResourceManagement+Util+DelayedActionManager+DelegateInfo"
)]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Util", "DelayedActionManager/DelegateInfo", feature = "UnityEngine+ResourceManagement+Util+DelayedActionManager+DelegateInfo")]
    struct DelayedActionManager_DelegateInfo {
        fields {
            pub m_Id: i32,
            pub m_Delegate: __il::Gc<crate::System::Delegate>,
            pub m_Target: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _InvocationTime_k__BackingField: f32,
        }
        methods {
            inst fn Invoke();
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(d: __il::Gc<crate::System::Delegate>, invocationTime: f32, p: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) = ".ctor";
            inst fn get_InvocationTime() -> f32;
            inst fn set_InvocationTime(value: f32);
        }
    }
}
