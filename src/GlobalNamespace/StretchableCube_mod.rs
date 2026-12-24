use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StretchableCube")]
cordl_type! {
    #[il2cpp("", "StretchableCube", feature = "StretchableCube")]
    class StretchableCube: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _uvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
        }
        consts {
            kHeight: f32 = 1f32;
            kLength: f32 = 1f32;
            kWidth: f32 = 1f32;
        }
        methods {
            inst fn Awake();
            inst fn CreateBox() -> __il::Gc<crate::UnityEngine::Mesh>;
            ctor fn New();
            inst fn OnDestroy();
            inst fn RecalculateUVs(uvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>);
            inst fn RefreshUVs();
            inst fn _ctor() = ".ctor";
        }
    }
}
