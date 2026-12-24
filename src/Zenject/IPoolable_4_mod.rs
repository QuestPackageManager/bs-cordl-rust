use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPoolable_4")]
cordl_type! {
    #[il2cpp("Zenject", "IPoolable`4", feature = "Zenject+IPoolable_4")]
    interface IPoolable_4<TParam1, TParam2, TParam3, TParam4>, contract = IPoolable_4_Methods {
        methods {
            virtual(0) fn OnDespawned();
            virtual(1) fn OnSpawned(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4);
        }
    }
}
