use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+UI+IModifiableState")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.UI", "IModifiableState", feature = "Tayx+Graphy+UI+IModifiableState")]
    interface IModifiableState, contract = IModifiableState_Methods {
        methods {
            virtual(0) fn SetState(newState: crate::Tayx::Graphy::GraphyManager_ModuleState, silentUpdate: bool);
        }
    }
}
