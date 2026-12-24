use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandaloneMonobehavior")]
cordl_type! {
    #[il2cpp("", "StandaloneMonobehavior", feature = "StandaloneMonobehavior")]
    class StandaloneMonobehavior: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IStandaloneMonobehavior,
        }
        fields {
            pub _readyTcs: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>,
            pub _isRunning: bool,
            pub _startTime: f32,
            pub _lastFrameTimings: __il::Gc<__il::Il2CppArray<crate::UnityEngine::FrameTiming>>,
            pub _lastFrameTimeCount: i32,
        }
        methods {
            inst fn Awake();
            static fn Create<T>() -> T;
            inst fn GetLastFrameTime() -> f32;
            ctor fn New();
            virtual(11) fn OnApplicationPause(pauseStatus: bool);
            virtual(10) fn OnDestroy();
            inst fn RunAsync(runner: __il::Gc<crate::GlobalNamespace::IStandaloneThreadRunner>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn RunAsyncCoroutine(tcs: __il::Gc<crate::System::Threading::Tasks::TaskCompletionSource_1<bool>>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(8) fn Start();
            inst fn Stop();
            virtual(9) fn Update();
            inst fn WhenReady(action: __il::Gc<crate::System::Action>);
            inst fn WhenReadyAsync(action: __il::Gc<crate::System::Func_1<__il::Gc<crate::System::Threading::Tasks::Task>>>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
            inst fn get_deltaTime() -> f32;
            inst fn get_frameCount() -> i32;
            inst fn get_isReady() -> bool;
            inst fn get_lastFrameTime() -> f32;
            inst fn get_objectLifeTime() -> f32;
        }
    }
}
