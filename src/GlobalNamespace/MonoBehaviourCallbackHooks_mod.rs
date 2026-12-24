use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MonoBehaviourCallbackHooks")]
cordl_type! {
    #[il2cpp("", "MonoBehaviourCallbackHooks", feature = "MonoBehaviourCallbackHooks")]
    class MonoBehaviourCallbackHooks: crate::UnityEngine::ResourceManagement::Util::ComponentSingleton_1<__il::Gc<crate::GlobalNamespace::MonoBehaviourCallbackHooks>>, marker = UnityObject {
        fields {
            pub m_OnUpdateDelegate: __il::Gc<crate::System::Action_1<f32>>,
            pub m_OnLateUpdateDelegate: __il::Gc<crate::System::Action_1<f32>>,
        }
        methods {
            virtual(4) fn GetGameObjectName() -> __il::Gc<__il::Il2CppString>;
            inst fn LateUpdate();
            ctor fn New();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_OnLateUpdateDelegate(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn add_OnUpdateDelegate(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn remove_OnLateUpdateDelegate(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn remove_OnUpdateDelegate(value: __il::Gc<crate::System::Action_1<f32>>);
        }
    }
}
