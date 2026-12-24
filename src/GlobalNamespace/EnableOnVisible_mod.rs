use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnableOnVisible")]
cordl_type! {
    #[il2cpp("", "EnableOnVisible", feature = "EnableOnVisible")]
    class EnableOnVisible: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub VisibilityChangedEvent: __il::Gc<crate::System::Action_1<bool>>,
            pub _components: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Behaviour>>>,
        }
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnBecameInvisible();
            inst fn OnBecameVisible();
            inst fn _ctor() = ".ctor";
            inst fn add_VisibilityChangedEvent(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn remove_VisibilityChangedEvent(value: __il::Gc<crate::System::Action_1<bool>>);
        }
    }
}
