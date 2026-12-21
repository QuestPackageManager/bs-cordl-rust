use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+VertexHelper")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "VertexHelper", feature = "UnityEngine+UI+VertexHelper")]
    class VertexHelper: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub m_Colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color32>>,
            pub m_Uv0S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub m_Uv1S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub m_Uv2S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub m_Uv3S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub m_Normals: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>,
            pub m_Tangents: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>,
            pub m_Indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_ListsInitalized: bool,
        }
        methods {
            inst fn AddTriangle(idx0: i32, idx1: i32, idx2: i32);
            inst fn AddUIVertexQuad(verts: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIVertex>>);
            inst fn AddUIVertexStream(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>, indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn AddUIVertexTriangleStream(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>);
            inst fn AddVert_UIVertex3(v: crate::UnityEngine::UIVertex) = "AddVert";
            inst fn AddVert_Vector3_Color32_Vector4_2(position: crate::UnityEngine::Vector3, color: crate::UnityEngine::Color32, uv0: crate::UnityEngine::Vector4) = "AddVert";
            inst fn AddVert_Vector3_Color32_Vector4_Vector4_Vector3_Vector4_1(position: crate::UnityEngine::Vector3, color: crate::UnityEngine::Color32, uv0: crate::UnityEngine::Vector4, uv1: crate::UnityEngine::Vector4, normal: crate::UnityEngine::Vector3, tangent: crate::UnityEngine::Vector4) = "AddVert";
            inst fn AddVert_Vector3_Color32_Vector4_Vector4_Vector4_Vector4_Vector3_Vector4_0(position: crate::UnityEngine::Vector3, color: crate::UnityEngine::Color32, uv0: crate::UnityEngine::Vector4, uv1: crate::UnityEngine::Vector4, uv2: crate::UnityEngine::Vector4, uv3: crate::UnityEngine::Vector4, normal: crate::UnityEngine::Vector3, tangent: crate::UnityEngine::Vector4) = "AddVert";
            inst fn Clear();
            inst fn Dispose();
            inst fn FillMesh(mesh: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn GetUIVertexStream(stream: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>);
            inst fn InitializeListIfRequired();
            ctor fn New_0();
            ctor fn New_Mesh1(m: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn PopulateUIVertex(vertex: __il::ByRefMut<crate::UnityEngine::UIVertex>, i: i32);
            inst fn SetUIVertex(vertex: crate::UnityEngine::UIVertex, i: i32);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Mesh1(m: __il::Gc<crate::UnityEngine::Mesh>) = ".ctor";
            inst fn get_currentIndexCount() -> i32;
            inst fn get_currentVertCount() -> i32;
        }
    }
}
