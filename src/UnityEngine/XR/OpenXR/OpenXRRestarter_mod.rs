use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRRestarter")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRRestarter", feature = "UnityEngine+XR+OpenXR+OpenXRRestarter")]
    class OpenXRRestarter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub onAfterRestart: __il::Gc<crate::System::Action>,
            pub onAfterShutdown: __il::Gc<crate::System::Action>,
            pub onQuit: __il::Gc<crate::System::Action>,
            pub onAfterCoroutine: __il::Gc<crate::System::Action>,
            pub onAfterSuccessfulRestart: __il::Gc<crate::System::Action>,
            pub m_Coroutine: __il::Gc<crate::UnityEngine::Coroutine>,
            pub m_PauseAndRestartCoroutineCountLock: __il::Gc<crate::UnityEngine::Object>,
        }
        methods {
            inst fn DecrementPauseAndRestartCoroutineCount();
            inst fn IncrementPauseAndRestartCoroutineCount();
            ctor fn New();
            inst fn PauseAndRetryInitialization();
            inst fn PauseAndRetryInitializationCoroutine(pauseTimeInSeconds: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn PauseAndShutdownAndRestart();
            inst fn PauseAndShutdownAndRestartCoroutine(pauseTimeInSeconds: f32) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn ResetCallbacks();
            inst fn RestartCoroutine(shouldRestart: bool, shouldShutdown: bool) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn Shutdown();
            inst fn ShutdownAndRestart();
            inst fn _ctor() = ".ctor";
            static fn get_DisableApplicationQuit() -> bool;
            static fn get_Instance() -> __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRRestarter>;
            static fn get_PauseAndRestartAttempts() -> i32;
            static fn get_PauseAndRestartCoroutineCount() -> i32;
            static fn get_TimeBetweenRestartAttempts() -> f32;
            inst fn get_isRunning() -> bool;
            static fn set_DisableApplicationQuit(value: bool);
            static fn set_TimeBetweenRestartAttempts(value: f32);
        }
    }
}
