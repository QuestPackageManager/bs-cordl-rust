use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+ILateTickable")]
cordl_type! {
    #[il2cpp("Zenject", "ILateTickable", feature = "Zenject+ILateTickable")]
    interface ILateTickable {
        methods {
            virtual(0) fn LateTick();
        }
    }
}
