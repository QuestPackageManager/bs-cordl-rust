use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPoolable_9")]
cordl_type! {
    #[il2cpp("Zenject", "IPoolable`9", feature = "Zenject+IPoolable_9")]
    interface IPoolable_9<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9>, contract = IPoolable_9_Methods {
        methods {
            virtual(0) fn OnDespawned();
            virtual(1) fn OnSpawned(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, p6: TParam6, p7: TParam7, p8: TParam8, p9: TParam9);
        }
    }
}
