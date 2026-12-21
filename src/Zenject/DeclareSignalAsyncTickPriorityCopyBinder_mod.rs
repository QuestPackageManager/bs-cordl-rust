use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DeclareSignalAsyncTickPriorityCopyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "DeclareSignalAsyncTickPriorityCopyBinder", feature = "Zenject+DeclareSignalAsyncTickPriorityCopyBinder")]
    class DeclareSignalAsyncTickPriorityCopyBinder: crate::Zenject::SignalTickPriorityCopyBinder {
        methods {
            ctor fn New(signalBindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>);
            inst fn RunAsync() -> __il::Gc<crate::Zenject::SignalTickPriorityCopyBinder>;
            inst fn RunSync() -> __il::Gc<crate::Zenject::SignalCopyBinder>;
            inst fn _ctor(signalBindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>) = ".ctor";
        }
    }
}
