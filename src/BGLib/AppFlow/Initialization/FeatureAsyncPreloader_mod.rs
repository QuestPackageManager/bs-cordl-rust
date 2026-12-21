use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+AppFlow+Initialization+FeatureAsyncPreloader")]
cordl_type! {
    #[il2cpp("BGLib.AppFlow.Initialization", "FeatureAsyncPreloader", feature = "BGLib+AppFlow+Initialization+FeatureAsyncPreloader")]
    class FeatureAsyncPreloader: crate::BGLib::AppFlow::Initialization::AsyncPreloader {
        consts {
            kFeatureAsyncPreloader: &'static str = "FeatureAsyncPreloader";
        }
        methods {
            ctor fn New();
            virtual(9) fn PreloadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
        }
    }
}
