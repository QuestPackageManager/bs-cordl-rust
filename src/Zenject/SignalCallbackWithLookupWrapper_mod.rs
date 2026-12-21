use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalCallbackWithLookupWrapper")]
cordl_type! {
    #[il2cpp("Zenject", "SignalCallbackWithLookupWrapper", feature = "Zenject+SignalCallbackWithLookupWrapper")]
    class SignalCallbackWithLookupWrapper: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _container: __il::Gc<crate::Zenject::DiContainer>,
            pub _signalBus: __il::Gc<crate::Zenject::SignalBus>,
            pub _lookupId: crate::System::Guid,
            pub _methodGetter: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>>>,
            pub _objectType: __il::Gc<crate::System::Type>,
            pub _signalType: __il::Gc<crate::System::Type>,
            pub _identifier: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn Dispose();
            ctor fn New(signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>, objectType: __il::Gc<crate::System::Type>, lookupId: crate::System::Guid, methodGetter: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>>>, signalBus: __il::Gc<crate::Zenject::SignalBus>, container: __il::Gc<crate::Zenject::DiContainer>);
            inst fn OnSignalFired(signal: __il::Gc<__il::Il2CppObject>);
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(signalBindInfo: __il::Gc<crate::Zenject::SignalBindingBindInfo>, objectType: __il::Gc<crate::System::Type>, lookupId: crate::System::Guid, methodGetter: __il::Gc<crate::System::Func_2<__il::Gc<__il::Il2CppObject>, __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>>>, signalBus: __il::Gc<crate::Zenject::SignalBus>, container: __il::Gc<crate::Zenject::DiContainer>) = ".ctor";
        }
    }
}
