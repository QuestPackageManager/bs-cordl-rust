use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TrailElement")]
cordl_type! {
    #[il2cpp("", "TrailElement", feature = "TrailElement")]
    class TrailElement: __il::Il2CppObject {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub normal: crate::UnityEngine::Vector3,
            pub distance: f32,
            pub localDistance: f32,
            pub _cordl_time: f32,
        }
        methods {
            inst fn CopyFrom(other: __il::Gc<crate::GlobalNamespace::TrailElement>);
            ctor fn New();
            inst fn SetData(start: crate::UnityEngine::Vector3, end: crate::UnityEngine::Vector3, _cordl_time: f32);
            inst fn SetDistance(value: f32);
            inst fn UpdateLocalDistance(prev: __il::Gc<crate::GlobalNamespace::TrailElement>);
            inst fn _ctor() = ".ctor";
        }
    }
}
