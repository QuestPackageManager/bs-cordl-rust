use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ITickable")]
cordl_type! {
    #[il2cpp("Zenject", "ITickable", feature = "Zenject+ITickable")]
    interface ITickable {
        methods {
            virtual(0) fn Tick();
        }
    }
}
