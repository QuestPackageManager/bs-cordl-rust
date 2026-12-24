use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Tayx+Graphy+Utils+G_Singleton_1")]
cordl_type! {
    #[il2cpp("Tayx.Graphy.Utils", "G_Singleton`1", feature = "Tayx+Graphy+Utils+G_Singleton_1")]
    class G_Singleton_1<T>: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        methods {
            inst fn Awake();
            ctor fn New();
            inst fn OnDestroy();
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> T;
        }
    }
}
