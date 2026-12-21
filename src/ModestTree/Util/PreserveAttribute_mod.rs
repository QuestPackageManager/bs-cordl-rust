use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ModestTree+Util+PreserveAttribute")]
cordl_type! {
    #[il2cpp("ModestTree.Util", "PreserveAttribute", feature = "ModestTree+Util+PreserveAttribute")]
    class PreserveAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
