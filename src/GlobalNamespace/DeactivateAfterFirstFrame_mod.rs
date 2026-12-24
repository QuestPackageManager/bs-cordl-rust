use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DeactivateAfterFirstFrame")]
cordl_type! {
    #[il2cpp("", "DeactivateAfterFirstFrame", feature = "DeactivateAfterFirstFrame")]
    class DeactivateAfterFirstFrame: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn Start() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn _ctor() = ".ctor";
        }
    }
}
