use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+SignalSubscription")]
cordl_type! {
    #[il2cpp("Zenject", "SignalSubscription", feature = "Zenject+SignalSubscription")]
    class SignalSubscription: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
            crate::Zenject::IPoolable_2<__il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, __il::Gc<crate::Zenject::SignalDeclaration>>,
        }
        fields {
            pub _pool: __il::Gc<crate::Zenject::SignalSubscription_Pool>,
            pub _callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>,
            pub _declaration: __il::Gc<crate::Zenject::SignalDeclaration>,
            pub _signalId: crate::Zenject::BindingId,
        }
        types {
            #[cfg(feature = "Zenject+SignalSubscription+Pool")]
            pub Pool = crate::Zenject::SignalSubscription_Pool;
        }
        methods {
            inst fn Dispose();
            inst fn Invoke(signal: __il::Gc<__il::Il2CppObject>);
            ctor fn New(pool: __il::Gc<crate::Zenject::SignalSubscription_Pool>);
            inst fn OnDeclarationDespawned();
            inst fn OnDespawned();
            inst fn OnSpawned(callback: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, declaration: __il::Gc<crate::Zenject::SignalDeclaration>);
            inst fn SetDefaults();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor(pool: __il::Gc<crate::Zenject::SignalSubscription_Pool>) = ".ctor";
            inst fn get_SignalId() -> crate::Zenject::BindingId;
        }
    }
}
#[cfg(feature = "cordl_class_Zenject+SignalSubscription+Pool")]
cordl_type! {
    #[il2cpp("Zenject", "SignalSubscription/Pool", feature = "Zenject+SignalSubscription+Pool")]
    class SignalSubscription_Pool: crate::Zenject::PoolableMemoryPool_3<__il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppObject>>>, __il::Gc<crate::Zenject::SignalDeclaration>, __il::Gc<crate::Zenject::SignalSubscription>> {
        methods {
            ctor fn New();
            static fn __zenCreate(P_0: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppObject>;
            static fn __zenCreateInjectTypeInfo() -> __il::Gc<crate::Zenject::InjectTypeInfo>;
            inst fn _ctor() = ".ctor";
        }
    }
}
