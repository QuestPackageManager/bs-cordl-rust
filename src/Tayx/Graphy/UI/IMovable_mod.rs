use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+UI+IMovable")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.UI", "IMovable", feature = "Tayx+Graphy+UI+IMovable")]
    interface IMovable, contract = IMovable_Methods {
        methods {
            virtual(0) fn SetPosition(newModulePosition: crate::Tayx::Graphy::GraphyManager_ModulePosition);
        }
    }
}
