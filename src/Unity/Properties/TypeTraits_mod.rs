use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Properties+TypeTraits")]
cordl_type! {
    #[il2cpp("Unity.Properties", "TypeTraits", feature = "Unity+Properties+TypeTraits")]
    class TypeTraits: __il::Il2CppObject {
        methods {
            static fn IsContainer(_cordl_type: __il::Gc<crate::System::Type>) -> bool;
        }
    }
}
