use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncInstallerRegistry")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncInstallerRegistry", feature = "BGLib+AppFlow+Initialization+AsyncInstallerRegistry")]
    class AsyncInstallerRegistry: __il::Il2CppObject {
        implements {
            crate::BGLib::AppFlow::Initialization::IInstallerRegistry,
        }
        fields {
            pub installers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::Zenject::IInstaller>>>,
        }
        methods {
            inst fn AddInstaller(newInstaller: __il::Gc<crate::Zenject::IInstaller>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
