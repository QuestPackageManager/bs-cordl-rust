use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RepaintData")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RepaintData", feature = "UnityEngine+UIElements+RepaintData")]
    class RepaintData: __il::Il2CppObject {
        fields {
            pub _currentOffset_k__BackingField: crate::UnityEngine::Matrix4x4,
            pub _mousePosition_k__BackingField: crate::UnityEngine::Vector2,
            pub _currentWorldClip_k__BackingField: crate::UnityEngine::Rect,
            pub _repaintEvent_k__BackingField: __il::Gc<crate::UnityEngine::Event>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_currentOffset() -> crate::UnityEngine::Matrix4x4;
            inst fn get_currentWorldClip() -> crate::UnityEngine::Rect;
            inst fn get_repaintEvent() -> __il::Gc<crate::UnityEngine::Event>;
            inst fn set_repaintEvent(value: __il::Gc<crate::UnityEngine::Event>);
        }
    }
}
