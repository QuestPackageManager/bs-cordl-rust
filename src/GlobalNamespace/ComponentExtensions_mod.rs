use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ComponentExtensions")]
cordl_type! {
    #[il2cpp("", "ComponentExtensions", feature = "ComponentExtensions")]
    class ComponentExtensions: __il::Il2CppObject {
        methods {
            static fn GetComponentInParentOnly<T>(c: __il::Gc<crate::UnityEngine::Component>) -> T;
        }
    }
}
