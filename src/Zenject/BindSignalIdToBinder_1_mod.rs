use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+BindSignalIdToBinder_1")]
cordl_type! {
    #[il2cpp("Zenject", "BindSignalIdToBinder`1", feature = "Zenject+BindSignalIdToBinder_1")]
    class BindSignalIdToBinder_1<TSignal>: crate::Zenject::BindSignalToBinder_1<TSignal> {
        methods {
            ctor fn New(container: __il::Gc<crate::Zenject::DiContainer>, signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>);
            inst fn WithId(identifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::BindSignalToBinder_1<TSignal>>;
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(container: __il::Gc<crate::Zenject::DiContainer>, signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>) = ".ctor";
        }
    }
}
