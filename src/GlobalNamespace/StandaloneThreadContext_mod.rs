use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StandaloneThreadContext")]
cordl_type! {
    #[il2cpp("", "StandaloneThreadContext", feature = "StandaloneThreadContext")]
    class StandaloneThreadContext: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IStandaloneThreadRunner,
        }
        methods {
            ctor fn New();
            inst fn Run(runnable: __il::Gc<crate::GlobalNamespace::IStandaloneThreadRunnable>);
            inst fn _ctor() = ".ctor";
        }
    }
}
