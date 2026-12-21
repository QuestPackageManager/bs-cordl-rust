use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalCallbackWrapper")]
cordl_type! {
    #[il2cpp("Zenject", "SignalCallbackWrapper", feature = "Zenject+SignalCallbackWrapper")]
    class SignalCallbackWrapper: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _signalBus: __il::Gc<crate::Zenject::SignalBus>,
            pub _action: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>,
            pub _signalType: __il::Gc<crate::System::Type>,
            pub _identifier: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Dispose();
            ctor fn New(bindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>, action: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, signalBus: __il::Gc<crate::Zenject::SignalBus>);
            inst fn OnSignalFired(signal: __il::Gc<__il::Il2CppObject>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(bindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>, action: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, signalBus: __il::Gc<crate::Zenject::SignalBus>) = ".ctor";
        }
    }
}
