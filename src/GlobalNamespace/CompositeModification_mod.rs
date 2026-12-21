use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CompositeModification")]
cordl_type! {
    #[il2cpp("", "CompositeModification", feature = "CompositeModification")]
    class CompositeModification: __il::Il2CppObject {
        fields {
            pub _flags: crate::GlobalNamespace::CompositeModificationFlags,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_flags() -> crate::GlobalNamespace::CompositeModificationFlags;
            inst fn set_flags(value: crate::GlobalNamespace::CompositeModificationFlags);
        }
    }
}
