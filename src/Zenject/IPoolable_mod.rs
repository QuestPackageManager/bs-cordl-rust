use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IPoolable")]
cordl_type! {
    #[il2cpp("Zenject", "IPoolable", feature = "Zenject+IPoolable")]
    interface IPoolable, contract = IPoolable_Methods {
        methods {
            virtual(0) fn OnDespawned();
            virtual(1) fn OnSpawned();
        }
    }
}
