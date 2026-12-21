use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+AsyncPreloader")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "AsyncPreloader", feature = "BGLib+AppFlow+Initialization+AsyncPreloader")]
    class AsyncPreloader: crate::Zenject::MonoInstaller {
        methods {
            ctor fn New();
            virtual(9) fn PreloadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
        }
    }
}
