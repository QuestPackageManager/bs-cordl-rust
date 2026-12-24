use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_OVROverlayMeshGenerator")]
cordl_type! {
    #[il2cpp("", "OVROverlayMeshGenerator", feature = "OVROverlayMeshGenerator")]
    class OVROverlayMeshGenerator: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _Tris: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub _UV: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector2>>,
            pub _CubeUV: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub _Verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub _CameraRoot: __il::Gc<crate::UnityEngine::Transform>,
            pub _LastDestRectLeft: crate::UnityEngine::Rect,
            pub _LastPosition: crate::UnityEngine::Vector3,
            pub _LastRotation: crate::UnityEngine::Quaternion,
            pub _LastScale: crate::UnityEngine::Vector3,
            pub _LastTextureDimension: crate::UnityEngine::Rendering::TextureDimension,
            pub _LastShape: crate::GlobalNamespace::OVROverlay_OverlayShape,
            pub _LastSrcRectLeft: crate::UnityEngine::Rect,
            pub _Mesh: __il::Gc<crate::UnityEngine::Mesh>,
            pub _MeshCollider: __il::Gc<crate::UnityEngine::MeshCollider>,
            pub _MeshFilter: __il::Gc<crate::UnityEngine::MeshFilter>,
            pub _MeshRenderer: __il::Gc<crate::UnityEngine::MeshRenderer>,
            pub _Overlay: __il::Gc<crate::GlobalNamespace::OVROverlay>,
            pub _Transform: __il::Gc<crate::UnityEngine::Transform>,
            pub _PreviewMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        types {
            #[cfg(feature = "OVROverlayMeshGenerator+CubeFace")]
            pub CubeFace = crate::GlobalNamespace::OVROverlayMeshGenerator_CubeFace;
        }
        methods {
            static fn BuildCube(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, uv: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector2>>, cubeUV: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, triangles: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, scale: crate::UnityEngine::Vector3, worldScale: f32, subQuads: i32, expandCoefficient: f32);
            static fn BuildHemicylinder(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, uv: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector2>>, triangles: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, scale: crate::UnityEngine::Vector3, rect: crate::UnityEngine::Rect, longitudes: i32);
            static fn BuildQuad(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, uv: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector2>>, triangles: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, rect: crate::UnityEngine::Rect);
            static fn BuildSphere(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, uv: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector2>>, triangles: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, scale: crate::UnityEngine::Vector3, rect: crate::UnityEngine::Rect, worldScale: f32, latitudes: i32, longitudes: i32, expandCoefficient: f32);
            static fn GenerateMesh(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, uvs: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector2>>, cubeUVs: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, tris: __il::Gc<crate::System::Collections::Generic::List_1<i32>>, shape: crate::GlobalNamespace::OVROverlay_OverlayShape, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, scale: crate::UnityEngine::Vector3, rect: crate::UnityEngine::Rect);
            static fn GetCubeUV(face: crate::GlobalNamespace::OVROverlayMeshGenerator_CubeFace, sideU: f32, sideV: f32, expandScale: f32, expandOffset: f32) -> crate::UnityEngine::Vector2;
            static fn GetCubeVert(face: crate::GlobalNamespace::OVROverlayMeshGenerator_CubeFace, sideU: f32, sideV: f32) -> crate::UnityEngine::Vector3;
            static fn GetSphereUV(theta: f32, phi: f32, expandScale: f32) -> crate::UnityEngine::Vector2;
            static fn GetSphereVert(theta: f32, phi: f32) -> crate::UnityEngine::Vector3;
            inst fn Initialize();
            static fn InverseTransformVert(vert: __il::ByRef<crate::UnityEngine::Vector3>, position: __il::ByRef<crate::UnityEngine::Vector3>, scale: __il::ByRef<crate::UnityEngine::Vector3>, worldScale: f32) -> crate::UnityEngine::Vector3;
            ctor fn New();
            inst fn OnDestroy();
            inst fn OnEnable();
            inst fn SetOverlay(overlay: __il::Gc<crate::GlobalNamespace::OVROverlay>);
            inst fn TryUpdateMesh();
            inst fn UpdateMesh(shape: crate::GlobalNamespace::OVROverlay_OverlayShape, position: crate::UnityEngine::Vector3, rotation: crate::UnityEngine::Quaternion, scale: crate::UnityEngine::Vector3, rect: crate::UnityEngine::Rect, cubemap: bool);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_OVROverlayMeshGenerator+CubeFace")]
cordl_type! {
    #[il2cpp("", "OVROverlayMeshGenerator/CubeFace")]
    enum OVROverlayMeshGenerator_CubeFace: i32 {
        Back = 2i32,
        Bottom = 0i32,
        COUNT = 6i32,
        Front = 1i32,
        Left = 4i32,
        Right = 3i32,
        Top = 5i32,
    }
}
