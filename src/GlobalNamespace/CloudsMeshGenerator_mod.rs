use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CloudsMeshGenerator")]
cordl_type! {
    #[il2cpp("", "CloudsMeshGenerator", feature = "CloudsMeshGenerator")]
    class CloudsMeshGenerator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _meshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _meshName: __il::Gc<__il::Il2CppString>,
            pub _pauseGenerator: bool,
            pub _bottomPushEnabled: bool,
            pub _bottomPushDistance: f32,
            pub _bottomScaleTopBottom: crate::UnityEngine::Vector2,
            pub _bottomHorizontalScale: f32,
            pub _drawRingGizmos: bool,
            pub _prohibitedRadii: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius>>,
            pub _meshSize: crate::UnityEngine::Vector2,
            pub _sizeRandomness: f32,
            pub _ratioRandomness: f32,
            pub _perMeshRadiusOffset: f32,
            pub _possibleColors: __il::Gc<crate::UnityEngine::Gradient>,
            pub _randomSeed: i32,
            pub _heightRandomness: f32,
            pub _ringRotationRandomness: f32,
            pub _ringCount: i32,
            pub _meshesPerRadius: f32,
            pub _radiusCloseFar: crate::UnityEngine::Vector2,
            pub _sizeCloseFar: crate::UnityEngine::Vector2,
            pub _heightCloseFar: __il::Gc<crate::UnityEngine::AnimationCurve>,
            pub _lowPolyThreshold: f32,
            pub _flipNormals: bool,
            pub _curveMesh: bool,
            pub _clouds: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::CloudsMeshGenerator_Cloud>>,
            pub _meshCount: i32,
            pub _vertexCount: i32,
            pub _generatedMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _meshBounds: crate::UnityEngine::Bounds,
            pub _radiusChunks: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk>>,
            pub _rings: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::CloudsMeshGenerator_Ring>>,
            pub _sortedProhibitedRadii: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius>>,
        }
        types {
            #[cfg(feature = "CloudsMeshGenerator+Cloud")]
            pub Cloud = crate::GlobalNamespace::CloudsMeshGenerator_Cloud;
            #[cfg(feature = "CloudsMeshGenerator+ProhibitedRadius")]
            pub ProhibitedRadius = crate::GlobalNamespace::CloudsMeshGenerator_ProhibitedRadius;
            #[cfg(feature = "CloudsMeshGenerator+RadiusChunk")]
            pub RadiusChunk = crate::GlobalNamespace::CloudsMeshGenerator_RadiusChunk;
            #[cfg(feature = "CloudsMeshGenerator+Ring")]
            pub Ring = crate::GlobalNamespace::CloudsMeshGenerator_Ring;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Cloud")]
cordl_type! {
    #[il2cpp("", "CloudsMeshGenerator/Cloud", feature = "CloudsMeshGenerator+Cloud")]
    struct CloudsMeshGenerator_Cloud {
        fields {
            pub precisionOpaqueMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub lowPolyMesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub sizeModifier: f32,
            pub bottomThreshold: f32,
            pub weight: i32,
            pub precisionVertexCount: i32,
            pub lowPolyVertexCount: i32,
            pub generatedCount: i32,
        }
    }
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+ProhibitedRadius")]
cordl_type! {
    #[il2cpp("", "CloudsMeshGenerator/ProhibitedRadius", feature = "CloudsMeshGenerator+ProhibitedRadius")]
    struct CloudsMeshGenerator_ProhibitedRadius {
        fields {
            pub transform: __il::Gc<crate::UnityEngine::Transform>,
            pub distance: f32,
            pub radius: f32,
        }
    }
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+RadiusChunk")]
cordl_type! {
    #[il2cpp("", "CloudsMeshGenerator/RadiusChunk", feature = "CloudsMeshGenerator+RadiusChunk")]
    struct CloudsMeshGenerator_RadiusChunk {
        fields {
            pub normalizedStart: f32,
            pub normalizedEnd: f32,
            pub absoluteStart: f32,
            pub absoluteEnd: f32,
        }
    }
}
#[cfg(feature = "cordl_class_CloudsMeshGenerator+Ring")]
cordl_type! {
    #[il2cpp("", "CloudsMeshGenerator/Ring", feature = "CloudsMeshGenerator+Ring")]
    struct CloudsMeshGenerator_Ring {
        fields {
            pub radius: f32,
            pub normalizedRadius: f32,
            pub meshCount: i32,
            pub cloudIDs: __il::Gc<__il::Il2CppArray<i32>>,
            pub sizeMultiplier: f32,
        }
    }
}
