use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_Unity+IL2CPP+CompilerServices+Il2CppEagerStaticClassConstructionAttribute"
)]
cordl_type! {
    #[il2cpp("Unity.IL2CPP.CompilerServices", "Il2CppEagerStaticClassConstructionAttribute", feature = "Unity+IL2CPP+CompilerServices+Il2CppEagerStaticClassConstructionAttribute")]
    class Il2CppEagerStaticClassConstructionAttribute: crate::System::Attribute {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
