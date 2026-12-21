use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DeclareSignalRequireHandlerAsyncTickPriorityCopyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "DeclareSignalRequireHandlerAsyncTickPriorityCopyBinder", feature = "Zenject+DeclareSignalRequireHandlerAsyncTickPriorityCopyBinder")]
    class DeclareSignalRequireHandlerAsyncTickPriorityCopyBinder: crate::Zenject::DeclareSignalAsyncTickPriorityCopyBinder {
        methods {
            ctor fn New(signalBindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>);
            inst fn OptionalSubscriber() -> __il::Gc<crate::Zenject::DeclareSignalAsyncTickPriorityCopyBinder>;
            inst fn OptionalSubscriberWithWarning() -> __il::Gc<crate::Zenject::DeclareSignalAsyncTickPriorityCopyBinder>;
            inst fn RequireSubscriber() -> __il::Gc<crate::Zenject::DeclareSignalAsyncTickPriorityCopyBinder>;
            inst fn _ctor(signalBindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>) = ".ctor";
        }
    }
}
