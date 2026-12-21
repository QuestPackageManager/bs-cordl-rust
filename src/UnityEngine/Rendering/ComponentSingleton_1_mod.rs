use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ComponentSingleton_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ComponentSingleton`1", feature = "UnityEngine+Rendering+ComponentSingleton_1")]
    class ComponentSingleton_1<TType>: __il::Il2CppObject {
        methods {
            static fn Release();
            static fn get_instance() -> TType;
        }
    }
}
