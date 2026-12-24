use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IStandaloneThreadRunner")]
cordl_type! {
    #[il2cpp("", "IStandaloneThreadRunner", feature = "IStandaloneThreadRunner")]
    interface IStandaloneThreadRunner, contract = IStandaloneThreadRunner_Methods {
        methods {
            virtual(0) fn Run(runnable: __il::Gc<crate::GlobalNamespace::IStandaloneThreadRunnable>);
        }
    }
}
