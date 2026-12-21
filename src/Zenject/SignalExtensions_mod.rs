use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalExtensions")]
cordl_type! {
    #[il2cpp("Zenject", "SignalExtensions", feature = "Zenject+SignalExtensions")]
    class SignalExtensions: __il::Il2CppObject {
        methods {
            static fn BindSignal<TSignal>(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::Zenject::BindSignalIdToBinder_1<TSignal>>;
            static fn CreateDefaultSignalDeclarationBindInfo(container: __il::Gc<crate::Zenject::DiContainer>, signalType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::SignalDeclarationBindInfo>;
            static fn DeclareSignal<TSignal>(container: __il::Gc<crate::Zenject::DiContainer>) -> __il::Gc<crate::Zenject::DeclareSignalIdRequireHandlerAsyncTickPriorityCopyBinder>;
        }
    }
}
