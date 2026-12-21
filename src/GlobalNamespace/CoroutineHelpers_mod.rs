use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CoroutineHelpers")]
cordl_type! {
    #[il2cpp("", "CoroutineHelpers", feature = "CoroutineHelpers")]
    class CoroutineHelpers: __il::Il2CppObject {
        methods {
            static fn ExecuteAfterDelayCoroutine(action: __il::Gc<crate::System::Action>, timeSeconds: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn ExecuteAfterFrameEnd(action: __il::Gc<crate::System::Action>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            static fn StartSingleCoroutine(coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>, handle: __il::ByRefMut<__il::Gc<crate::UnityEngine::Coroutine>>, routine: __il::Gc<crate::System::Collections::IEnumerator>);
            static fn StopSingleCoroutine(coroutineStarter: __il::Gc<crate::GlobalNamespace::ICoroutineStarter>, handle: __il::ByRefMut<__il::Gc<crate::UnityEngine::Coroutine>>);
        }
    }
}
