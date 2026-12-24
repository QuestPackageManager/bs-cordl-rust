use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+IFixedTickable")]
cordl_type! {
    #[il2cpp("Zenject", "IFixedTickable", feature = "Zenject+IFixedTickable")]
    interface IFixedTickable, contract = IFixedTickable_Methods {
        methods {
            virtual(0) fn FixedTick();
        }
    }
}
