use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ICoroutineStarter")]
cordl_type! {
    #[il2cpp("", "ICoroutineStarter", feature = "ICoroutineStarter")]
    interface ICoroutineStarter, contract = ICoroutineStarter_Methods {
        methods {
            virtual(0) fn StartCoroutine(routine: __il::Gc<crate::System::Collections::IEnumerator>) -> __il::Gc<crate::UnityEngine::Coroutine>;
            virtual(1) fn StopCoroutine(routine: __il::Gc<crate::UnityEngine::Coroutine>);
        }
    }
}
