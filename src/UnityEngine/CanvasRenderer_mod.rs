use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+CanvasRenderer")]
cordl_type! {
    #[il2cpp("UnityEngine", "CanvasRenderer", feature = "UnityEngine+CanvasRenderer")]
    class CanvasRenderer: crate::UnityEngine::Component, marker = UnityObject {
        fields {
            pub _isMask_k__BackingField: bool,
        }
        methods {
            static fn AddUIVertexStream_List_1_List_1_1(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>, positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color32>>, uv0S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv1S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv2S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv3S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, normals: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, tangents: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>) = "AddUIVertexStream";
            static fn AddUIVertexStream_List_1_List_1_List_1_List_1_List_1_List_1_List_1_0(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>, positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color32>>, uv0S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv1S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, normals: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, tangents: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>) = "AddUIVertexStream";
            inst fn Clear();
            static fn Clear_Injected(_unity_self: crate::System::IntPtr);
            static fn CreateUIVertexStreamInternal(verts: __il::Gc<__il::Il2CppObject>, positions: __il::Gc<__il::Il2CppObject>, colors: __il::Gc<__il::Il2CppObject>, uv0S: __il::Gc<__il::Il2CppObject>, uv1S: __il::Gc<__il::Il2CppObject>, uv2S: __il::Gc<__il::Il2CppObject>, uv3S: __il::Gc<__il::Il2CppObject>, normals: __il::Gc<__il::Il2CppObject>, tangents: __il::Gc<__il::Il2CppObject>, indices: __il::Gc<__il::Il2CppObject>);
            static fn CreateUIVertexStream_List_1_List_1_1(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>, positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color32>>, uv0S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv1S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv2S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv3S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, normals: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, tangents: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = "CreateUIVertexStream";
            static fn CreateUIVertexStream_List_1_List_1_List_1_List_1_List_1_List_1_List_1_List_1_0(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>, positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color32>>, uv0S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv1S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, normals: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, tangents: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = "CreateUIVertexStream";
            inst fn DisableRectClipping();
            static fn DisableRectClipping_Injected(_unity_self: crate::System::IntPtr);
            inst fn EnableRectClipping(rect: crate::UnityEngine::Rect);
            static fn EnableRectClipping_Injected(_unity_self: crate::System::IntPtr, rect: __il::ByRef<crate::UnityEngine::Rect>);
            inst fn GetAlpha() -> f32;
            inst fn GetColor() -> crate::UnityEngine::Color;
            static fn GetColor_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Color>);
            inst fn GetInheritedAlpha() -> f32;
            static fn GetInheritedAlpha_Injected(_unity_self: crate::System::IntPtr) -> f32;
            inst fn GetMaterial_1() -> __il::Gc<crate::UnityEngine::Material> = "GetMaterial";
            static fn GetMaterial_Injected(_unity_self: crate::System::IntPtr, index: i32) -> crate::System::IntPtr;
            inst fn GetMaterial_i32_0(index: i32) -> __il::Gc<crate::UnityEngine::Material> = "GetMaterial";
            inst fn GetMesh() -> __il::Gc<crate::UnityEngine::Mesh>;
            static fn GetMesh_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetPopMaterial(index: i32) -> __il::Gc<crate::UnityEngine::Material>;
            static fn GetPopMaterial_Injected(_unity_self: crate::System::IntPtr, index: i32) -> crate::System::IntPtr;
            inst fn GetSecondaryTexture(index: i32) -> __il::Gc<crate::UnityEngine::Texture2D>;
            inst fn GetSecondaryTextureCount() -> i32;
            static fn GetSecondaryTextureCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn GetSecondaryTextureName(index: i32) -> __il::Gc<__il::Il2CppString>;
            static fn GetSecondaryTextureName_Injected(_unity_self: crate::System::IntPtr, index: i32, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetSecondaryTexture_Injected(_unity_self: crate::System::IntPtr, index: i32) -> crate::System::IntPtr;
            ctor fn New();
            inst fn SetAlpha(alpha: f32);
            inst fn SetAlphaTexture(texture: __il::Gc<crate::UnityEngine::Texture>);
            static fn SetAlphaTexture_Injected(_unity_self: crate::System::IntPtr, texture: crate::System::IntPtr);
            inst fn SetColor(color: crate::UnityEngine::Color);
            static fn SetColor_Injected(_unity_self: crate::System::IntPtr, color: __il::ByRef<crate::UnityEngine::Color>);
            static fn SetMaterial_Injected(_unity_self: crate::System::IntPtr, material: crate::System::IntPtr, index: i32);
            inst fn SetMaterial_Texture1(material: __il::Gc<crate::UnityEngine::Material>, texture: __il::Gc<crate::UnityEngine::Texture>) = "SetMaterial";
            inst fn SetMaterial_i32_0(material: __il::Gc<crate::UnityEngine::Material>, index: i32) = "SetMaterial";
            inst fn SetMesh(mesh: __il::Gc<crate::UnityEngine::Mesh>);
            static fn SetMesh_Injected(_unity_self: crate::System::IntPtr, mesh: crate::System::IntPtr);
            inst fn SetPopMaterial(material: __il::Gc<crate::UnityEngine::Material>, index: i32);
            static fn SetPopMaterial_Injected(_unity_self: crate::System::IntPtr, material: crate::System::IntPtr, index: i32);
            inst fn SetSecondaryTexture(index: i32, name: __il::Gc<__il::Il2CppString>, texture: __il::Gc<crate::UnityEngine::Texture2D>);
            inst fn SetSecondaryTextureCount(_cordl_size: i32);
            static fn SetSecondaryTextureCount_Injected(_unity_self: crate::System::IntPtr, _cordl_size: i32);
            static fn SetSecondaryTexture_Injected(_unity_self: crate::System::IntPtr, index: i32, name: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>, texture: crate::System::IntPtr);
            inst fn SetTexture(texture: __il::Gc<crate::UnityEngine::Texture>);
            static fn SetTexture_Injected(_unity_self: crate::System::IntPtr, texture: crate::System::IntPtr);
            inst fn SetVertices_Il2CppArray_i32_1(vertices: __il::Gc<__il::Il2CppArray<crate::UnityEngine::UIVertex>>, _cordl_size: i32) = "SetVertices";
            inst fn SetVertices_List_1_0(vertices: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>) = "SetVertices";
            static fn SplitIndicesStreamsInternal(verts: __il::Gc<__il::Il2CppObject>, indices: __il::Gc<__il::Il2CppObject>);
            static fn SplitUIVertexStreamsInternal(verts: __il::Gc<__il::Il2CppObject>, positions: __il::Gc<__il::Il2CppObject>, colors: __il::Gc<__il::Il2CppObject>, uv0S: __il::Gc<__il::Il2CppObject>, uv1S: __il::Gc<__il::Il2CppObject>, uv2S: __il::Gc<__il::Il2CppObject>, uv3S: __il::Gc<__il::Il2CppObject>, normals: __il::Gc<__il::Il2CppObject>, tangents: __il::Gc<__il::Il2CppObject>);
            static fn SplitUIVertexStreams_List_1_List_1_1(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>, positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color32>>, uv0S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv1S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv2S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv3S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, normals: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, tangents: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = "SplitUIVertexStreams";
            static fn SplitUIVertexStreams_List_1_List_1_List_1_List_1_List_1_List_1_List_1_List_1_0(verts: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIVertex>>, positions: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, colors: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Color32>>, uv0S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, uv1S: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, normals: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector3>>, tangents: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>, indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) = "SplitUIVertexStreams";
            inst fn _ctor() = ".ctor";
            inst fn get_absoluteDepth() -> i32;
            static fn get_absoluteDepth_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_clippingSoftness() -> crate::UnityEngine::Vector2;
            static fn get_clippingSoftness_Injected(_unity_self: crate::System::IntPtr, ret: __il::ByRefMut<crate::UnityEngine::Vector2>);
            inst fn get_cull() -> bool;
            inst fn get_cullTransparentMesh() -> bool;
            static fn get_cullTransparentMesh_Injected(_unity_self: crate::System::IntPtr) -> bool;
            static fn get_cull_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hasMoved() -> bool;
            static fn get_hasMoved_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hasPopInstruction() -> bool;
            static fn get_hasPopInstruction_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_hasRectClipping() -> bool;
            static fn get_hasRectClipping_Injected(_unity_self: crate::System::IntPtr) -> bool;
            inst fn get_isMask() -> bool;
            inst fn get_materialCount() -> i32;
            static fn get_materialCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_popMaterialCount() -> i32;
            static fn get_popMaterialCount_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn get_relativeDepth() -> i32;
            static fn get_relativeDepth_Injected(_unity_self: crate::System::IntPtr) -> i32;
            inst fn set_clippingSoftness(value: crate::UnityEngine::Vector2);
            static fn set_clippingSoftness_Injected(_unity_self: crate::System::IntPtr, value: __il::ByRef<crate::UnityEngine::Vector2>);
            inst fn set_cull(value: bool);
            inst fn set_cullTransparentMesh(value: bool);
            static fn set_cullTransparentMesh_Injected(_unity_self: crate::System::IntPtr, value: bool);
            static fn set_cull_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_hasPopInstruction(value: bool);
            static fn set_hasPopInstruction_Injected(_unity_self: crate::System::IntPtr, value: bool);
            inst fn set_isMask(value: bool);
            inst fn set_materialCount(value: i32);
            static fn set_materialCount_Injected(_unity_self: crate::System::IntPtr, value: i32);
            inst fn set_popMaterialCount(value: i32);
            static fn set_popMaterialCount_Injected(_unity_self: crate::System::IntPtr, value: i32);
        }
    }
}
