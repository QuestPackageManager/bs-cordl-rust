use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SaberTrailRenderer")]
cordl_type! {
    #[il2cpp("", "SaberTrailRenderer", feature = "SaberTrailRenderer")]
    class SaberTrailRenderer: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _meshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>,
            pub _indices: __il::Gc<__il::Il2CppArray<i32>>,
            pub _uvs: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>,
            pub _colors: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>,
            pub _trailWidth: f32,
            pub _inverseTrailDuration: f32,
            pub _inverseSegmentDuration: f32,
            pub _granularity: i32,
            pub _inverseGranularity: f32,
            pub _whiteSectionMaxDuration: f32,
        }
        consts {
            kMinMotionBlurSpeed: f32 = 2.5f32;
            kMotionBlurStrength: f32 = 0.8f32;
        }
        methods {
            virtual(4) fn Init(trailWidth: f32, trailDuration: f32, granularity: i32, whiteSectionMaxDuration: f32);
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnDisable();
            inst fn OnEnable();
            inst fn OnValidate();
            inst fn SetSortingOrder(sortingOrder: i32);
            inst fn SetTrailWidth(width: f32);
            inst fn UpdateIndices();
            inst fn UpdateMesh(trailElementCollection: __il::Gc<crate::GlobalNamespace::TrailElementCollection>, color: crate::UnityEngine::Color);
            virtual(5) fn UpdateVertices(trailElementCollection: __il::Gc<crate::GlobalNamespace::TrailElementCollection>, color: crate::UnityEngine::Color);
            inst fn _ctor() = ".ctor";
        }
    }
}
