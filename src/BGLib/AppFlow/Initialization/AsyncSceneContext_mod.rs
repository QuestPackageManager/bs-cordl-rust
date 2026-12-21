use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncSceneContext")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncSceneContext", feature = "BGLib+AppFlow+Initialization+AsyncSceneContext")]
    class AsyncSceneContext: crate::Zenject::SceneContext {
        fields {
            pub _asyncPreloaders: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::AppFlow::Initialization::AsyncPreloader>>>,
            pub _asyncInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstaller>>>,
            pub _state: crate::BGLib::AppFlow::Initialization::AsyncSceneContext_State,
            pub _registry: __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstallerRegistry>,
            pub _telemetryLoadersDurationMS_k__BackingField: i32,
            pub _telemetryInstallersDurationMS_k__BackingField: i32,
        }
        types {
            #[cfg(feature = "BGLib+AppFlow+Initialization+AsyncSceneContext+State")]
            pub State = crate::BGLib::AppFlow::Initialization::AsyncSceneContext_State;
        }
        methods {
            inst fn CreateContainerForLoading() -> __il::Gc<crate::Zenject::DiContainer>;
            inst fn CreateRegistry() -> __il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstallerRegistry>;
            virtual(6) fn InstallInstallers();
            inst fn LoadInstallersAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BGLib::AppFlow::Initialization::AsyncInstallerRegistry>>>;
            ctor fn New();
            virtual(8) fn Run();
            inst fn RunAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn __n__0() = "<>n__0";
            inst fn _ctor() = ".ctor";
            inst fn get_telemetryInstallersDurationMS() -> i32;
            inst fn get_telemetryLoadersDurationMS() -> i32;
            inst fn set_telemetryInstallersDurationMS(value: i32);
            inst fn set_telemetryLoadersDurationMS(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncSceneContext+State")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncSceneContext/State")]
    enum AsyncSceneContext_State: i32 {
        Initialized = 2i32,
        Initializing = 1i32,
        NotInitialized = 0i32,
    }
}
