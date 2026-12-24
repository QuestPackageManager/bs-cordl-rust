use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncLoader")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncLoader", feature = "BGLib+AppFlow+Initialization+AsyncLoader")]
    class AsyncLoader: crate::UnityEngine::MonoBehaviour, contract = AsyncLoader_Methods, marker = UnityObject {
        fields {
            pub _initializationTask: __il::Gc<crate::System::Threading::Tasks::Task>,
            pub _cancellationTokenSource: __il::Gc<crate::System::Threading::CancellationTokenSource>,
        }
        types {
            #[cfg(feature = "BGLib+AppFlow+Initialization+AsyncLoader+SynchronizationStep")]
            pub SynchronizationStep = crate::BGLib::AppFlow::Initialization::AsyncLoader_SynchronizationStep;
        }
        methods {
            inst fn LoadAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            abstract(5) fn LoadInternalAsync(registry: __il::Gc<crate::BGLib::AppFlow::Initialization::IInstallerRegistry>, container: __il::Gc<crate::Zenject::DiContainer>, cancellationToken: crate::System::Threading::CancellationToken) -> __il::Gc<crate::System::Threading::Tasks::Task>;
            ctor fn New();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn TryCancelTaskIfItRunning() -> bool;
            inst fn _ctor() = ".ctor";
            abstract(4) fn get_synchronizationStep() -> crate::BGLib::AppFlow::Initialization::AsyncLoader_SynchronizationStep;
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncLoader+SynchronizationStep")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncLoader/SynchronizationStep")]
    enum AsyncLoader_SynchronizationStep: i32 {
        AfterAsyncInstallers = 2i32,
        PreloadStep1 = 0i32,
        PreloadStep2 = 1i32,
    }
}
