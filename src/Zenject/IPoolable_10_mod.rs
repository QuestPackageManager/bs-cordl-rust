use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPoolable_10")]
cordl_type! {
    #[il2cpp("Zenject", "IPoolable`10", feature = "Zenject+IPoolable_10")]
    interface IPoolable_10<TParam1, TParam2, TParam3, TParam4, TParam5, TParam6, TParam7, TParam8, TParam9, TParam10>, contract = IPoolable_10_Methods {
        methods {
            virtual(0) fn OnDespawned();
            virtual(1) fn OnSpawned(p1: TParam1, p2: TParam2, p3: TParam3, p4: TParam4, p5: TParam5, p6: TParam6, p7: TParam7, p8: TParam8, p9: TParam9, p10: TParam10);
        }
    }
}
