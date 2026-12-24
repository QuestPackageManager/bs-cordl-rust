use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LineLight")]
cordl_type! {
    #[il2cpp("", "LineLight", feature = "LineLight")]
    class LineLight: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _p0: crate::UnityEngine::Vector3,
            pub _p1: crate::UnityEngine::Vector3,
            pub _color: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn OnDisable();
            inst fn OnDrawGizmos();
            inst fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn get_color() -> crate::UnityEngine::Color;
            static fn get_lineLights() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::LineLight>>>;
            inst fn get_p0() -> crate::UnityEngine::Vector3;
            inst fn get_p1() -> crate::UnityEngine::Vector3;
        }
    }
}
