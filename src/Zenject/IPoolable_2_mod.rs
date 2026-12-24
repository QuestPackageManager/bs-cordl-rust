use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPoolable_2")]
cordl_type! {
    #[il2cpp("Zenject", "IPoolable`2", feature = "Zenject+IPoolable_2")]
    interface IPoolable_2<TParam1, TParam2>, contract = IPoolable_2_Methods {
        methods {
            virtual(0) fn OnDespawned();
            virtual(1) fn OnSpawned(p1: TParam1, p2: TParam2);
        }
    }
}
