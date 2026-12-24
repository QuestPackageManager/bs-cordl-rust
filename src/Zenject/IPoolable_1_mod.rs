use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPoolable_1")]
cordl_type! {
    #[il2cpp("Zenject", "IPoolable`1", feature = "Zenject+IPoolable_1")]
    interface IPoolable_1<TParam1>, contract = IPoolable_1_Methods {
        methods {
            virtual(0) fn OnDespawned();
            virtual(1) fn OnSpawned(p1: TParam1);
        }
    }
}
