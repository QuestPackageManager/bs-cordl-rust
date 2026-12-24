use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnableAfterDelay")]
cordl_type! {
    #[il2cpp("", "EnableAfterDelay", feature = "EnableAfterDelay")]
    class EnableAfterDelay: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _component: __il::Gc<crate::UnityEngine::MonoBehaviour>,
        }
        methods {
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
