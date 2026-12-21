use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IStandaloneThreadRunnable")]
cordl_type! {
    #[il2cpp("", "IStandaloneThreadRunnable", feature = "IStandaloneThreadRunnable")]
    interface IStandaloneThreadRunnable {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(0) fn MoveNext() -> bool;
        }
    }
}
