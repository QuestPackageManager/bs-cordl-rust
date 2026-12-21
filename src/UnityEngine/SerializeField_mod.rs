use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SerializeField")]
cordl_type! {
    #[il2cpp("UnityEngine", "SerializeField", feature = "UnityEngine+SerializeField")]
    class SerializeField: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
