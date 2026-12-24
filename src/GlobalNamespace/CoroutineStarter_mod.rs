use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CoroutineStarter")]
cordl_type! {
    #[il2cpp("", "CoroutineStarter", feature = "CoroutineStarter")]
    class CoroutineStarter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::ICoroutineStarter,
        }
        methods {
            inst fn ICoroutineStarter_StartCoroutine(routine: __il::Gc<crate::System::Collections::IEnumerator>) -> __il::Gc<crate::UnityEngine::Coroutine> = "ICoroutineStarter.StartCoroutine";
            inst fn ICoroutineStarter_StopCoroutine(routine: __il::Gc<crate::UnityEngine::Coroutine>) = "ICoroutineStarter.StopCoroutine";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
