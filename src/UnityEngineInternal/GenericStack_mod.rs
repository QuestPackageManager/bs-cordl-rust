use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+GenericStack")]
cordl_type! {
    #[il2cpp("UnityEngineInternal", "GenericStack", feature = "UnityEngineInternal+GenericStack")]
    class GenericStack: crate::System::Collections::Stack {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
