use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ReflectionProbeBakingEffect")]
cordl_type! {
    #[il2cpp("", "ReflectionProbeBakingEffect", feature = "ReflectionProbeBakingEffect")]
    class ReflectionProbeBakingEffect: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _material: __il::Gc<crate::UnityEngine::Material>,
        }
        methods {
            ctor fn New();
            inst fn OnRenderImage(src: __il::Gc<crate::UnityEngine::RenderTexture>, dest: __il::Gc<crate::UnityEngine::RenderTexture>);
            inst fn _ctor() = ".ctor";
        }
    }
}
