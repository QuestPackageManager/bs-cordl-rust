use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPoolable_6")]
cordl_type! {
    #[il2cpp("Zenject", "IPoolable`6", feature = "Zenject+IPoolable_6")]
    interface IPoolable_6<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6>, contract = IPoolable_6_Methods {
        methods {
            virtual(0) fn OnDespawned();
            virtual(1) fn OnSpawned(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, p6: TParam6);
        }
    }
}
