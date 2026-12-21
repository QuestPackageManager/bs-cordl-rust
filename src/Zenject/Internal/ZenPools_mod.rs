use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+ZenPools")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "ZenPools", feature = "Zenject+Internal+ZenPools")]
    class ZenPools: __il::Il2CppObject {
        methods {
            static fn DespawnArray<T>(arr: __il::Gc<__il::Il2CppArray<T>>);
            static fn DespawnBindInfo(bindInfo: __il::Gc<crate::Zenject::BindInfo>);
            static fn DespawnDictionary<TKey, TValue>(dictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>);
            static fn DespawnHashSet<T>(set: __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>);
            static fn DespawnInjectContext(context: __il::Gc<crate::Zenject::InjectContext>);
            static fn DespawnList<T>(list: __il::Gc<crate::System::Collections::Generic::List_1<T>>);
            static fn DespawnLookupId(lookupId: __il::Gc<crate::Zenject::Internal::LookupId>);
            static fn DespawnStatement(statement: __il::Gc<crate::Zenject::BindStatement>);
            static fn NoDomainReloadInit();
            static fn SpawnArray<T>(length: i32) -> __il::Gc<__il::Il2CppArray<T>>;
            static fn SpawnBindInfo() -> __il::Gc<crate::Zenject::BindInfo>;
            static fn SpawnDictionary<TKey, TValue>() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<TKey, TValue>>;
            static fn SpawnHashSet<T>() -> __il::Gc<crate::System::Collections::Generic::HashSet_1<T>>;
            static fn SpawnInjectContext_InjectableInfo_InjectContext_Il2CppObject_Type_Il2CppObject1(container: __il::Gc<crate::Zenject::DiContainer>, injectableInfo: __il::Gc<crate::Zenject::InjectableInfo>, currentContext: __il::Gc<crate::Zenject::InjectContext>, targetInstance: __il::Gc<__il::Il2CppObject>, targetType: __il::Gc<crate::System::Type>, concreteIdentifier: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::Zenject::InjectContext> = "SpawnInjectContext";
            static fn SpawnInjectContext_Type0(container: __il::Gc<crate::Zenject::DiContainer>, memberType: __il::Gc<crate::System::Type>) -> __il::Gc<crate::Zenject::InjectContext> = "SpawnInjectContext";
            static fn SpawnList<T>() -> __il::Gc<crate::System::Collections::Generic::List_1<T>>;
            static fn SpawnLookupId(provider: __il::Gc<crate::Zenject::IProvider>, bindingId: crate::Zenject::BindingId) -> __il::Gc<crate::Zenject::Internal::LookupId>;
            static fn SpawnStatement() -> __il::Gc<crate::Zenject::BindStatement>;
        }
    }
}
