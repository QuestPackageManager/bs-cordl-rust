use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Zenject+Internal+PreserveAttribute")]
cordl_type! {
    #[il2cpp("Zenject.Internal", "PreserveAttribute", feature = "Zenject+Internal+PreserveAttribute")]
    class PreserveAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
