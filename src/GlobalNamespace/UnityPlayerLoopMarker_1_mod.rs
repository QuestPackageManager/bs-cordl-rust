use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityPlayerLoopMarker_1")]
cordl_type! {
    #[il2cpp("", "UnityPlayerLoopMarker`1", feature = "UnityPlayerLoopMarker_1")]
    class UnityPlayerLoopMarker_1<T>: __il::Il2CppObject, contract = UnityPlayerLoopMarker_1_Methods {
        methods {
            ctor fn New();
            static fn Update();
            inst fn _ctor() = ".ctor";
            static fn get_LastFrameTime() -> f64;
        }
    }
}
