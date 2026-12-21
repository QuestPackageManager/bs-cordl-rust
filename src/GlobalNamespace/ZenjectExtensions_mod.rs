use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ZenjectExtensions")]
cordl_type! {
    #[il2cpp("", "ZenjectExtensions", feature = "ZenjectExtensions")]
    class ZenjectExtensions: __il::Il2CppObject {
        methods {
            static fn InstantiatePrefabForComponentAt<T>(container: __il::Gc<crate::Zenject::DiContainer>, prefab: __il::Gc<crate::UnityEngine::Object>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, parent: __il::Gc<crate::UnityEngine::Transform>) -> T;
        }
    }
}
