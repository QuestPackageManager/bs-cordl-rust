use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPoolable_3")]
cordl_type! {
    #[il2cpp("Zenject", "IPoolable`3", feature = "Zenject+IPoolable_3")]
    interface IPoolable_3<TParam1, TParam2, TParam3>, contract = IPoolable_3_Methods {
        methods {
            virtual(0) fn OnDespawned();
            virtual(1) fn OnSpawned(p1: TParam1, p2: TParam2, p3: TParam3);
        }
    }
}
