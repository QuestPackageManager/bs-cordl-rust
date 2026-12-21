use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+DeclareSignalIdRequireHandlerAsyncTickPriorityCopyBinder")]
cordl_type! {
    #[il2cpp("Zenject", "DeclareSignalIdRequireHandlerAsyncTickPriorityCopyBinder", feature = "Zenject+DeclareSignalIdRequireHandlerAsyncTickPriorityCopyBinder")]
    class DeclareSignalIdRequireHandlerAsyncTickPriorityCopyBinder: crate::Zenject::DeclareSignalRequireHandlerAsyncTickPriorityCopyBinder {
        methods {
            ctor fn New(signalBindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::DeclareSignalRequireHandlerAsyncTickPriorityCopyBinder>;
            inst fn _ctor(signalBindInfo: __il::Gc<crate::Zenject::SignalDeclarationBindInfo>) = ".ctor";
        }
    }
}
