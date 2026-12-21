use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SerializeReference")]
cordl_type! {
    #[il2cpp("UnityEngine", "SerializeReference", feature = "UnityEngine+SerializeReference")]
    class SerializeReference: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
