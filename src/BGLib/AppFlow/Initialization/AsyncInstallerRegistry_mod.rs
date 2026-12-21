use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncInstallerRegistry")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncInstallerRegistry", feature = "BGLib+AppFlow+Initialization+AsyncInstallerRegistry")]
    class AsyncInstallerRegistry: __il::Il2CppObject {
        implements {
            crate::BGLib::AppFlow::Initialization::AsyncInstaller_IInstallerRegistry,
        }
        fields {
            pub monoInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::MonoInstaller>>>,
            pub scriptableObjectInstallers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::ScriptableObjectInstaller>>>,
        }
        methods {
            inst fn AddMonoInstaller(newMonoInstaller: __il::Gc<crate::Zenject::MonoInstaller>);
            inst fn AddScriptableObjectInstaller(newScriptableObjectInstaller: __il::Gc<crate::Zenject::ScriptableObjectInstaller>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
