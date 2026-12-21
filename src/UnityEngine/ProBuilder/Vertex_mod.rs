use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Vertex")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Vertex", feature = "UnityEngine+ProBuilder+Vertex")]
    class Vertex: __il::Il2CppObject {
        implements {
            crate::System::IEquatable_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>,
        }
        fields {
            pub m_Position: crate::UnityEngine::Vector3,
            pub m_Color: crate::UnityEngine::Color,
            pub m_Normal: crate::UnityEngine::Vector3,
            pub m_Tangent: crate::UnityEngine::Vector4,
            pub m_UV0: crate::UnityEngine::Vector2,
            pub m_UV2: crate::UnityEngine::Vector2,
            pub m_UV3: crate::UnityEngine::Vector4,
            pub m_UV4: crate::UnityEngine::Vector4,
            pub m_Attributes: crate::UnityEngine::ProBuilder::MeshArrays,
        }
        methods {
            static fn Add_Vertex0(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, b: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex> = "Add";
            inst fn Add_Vertex1(b: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) = "Add";
            static fn Average(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, indexes: __il::Gc<crate::System::Collections::Generic::IList_1<i32>>) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex>;
            static fn Divide_Vertex_f32_0(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, value: f32) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex> = "Divide";
            inst fn Divide_f32_1(value: f32) = "Divide";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vertex1(other: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) -> bool = "Equals";
            inst fn Equals_Vertex_MeshArrays2(other: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, mask: crate::UnityEngine::ProBuilder::MeshArrays) -> bool = "Equals";
            static fn GetArrays_IList_1_ByRefMut_ByRefMut_ByRefMut_ByRefMut_ByRefMut_ByRefMut_ByRefMut_ByRefMut0(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, position: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>, color: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>>, uv0: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>>, normal: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>, tangent: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>>, uv2: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>>, uv3: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>>, uv4: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>>) = "GetArrays";
            static fn GetArrays_MeshArrays1(vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>, position: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>, color: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Color>>>, uv0: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>>, normal: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector3>>>, tangent: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>>, uv2: __il::ByRefMut<__il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector2>>>, uv3: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>>, uv4: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Vector4>>>, attributes: crate::UnityEngine::ProBuilder::MeshArrays) = "GetArrays";
            virtual(2) fn GetHashCode() -> i32;
            inst fn HasArrays(attribute: crate::UnityEngine::ProBuilder::MeshArrays) -> bool;
            static fn Mix(x: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, y: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, weight: f32) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex>;
            static fn Multiply_Vertex_f32_0(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, value: f32) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex> = "Multiply";
            inst fn Multiply_f32_1(value: f32) = "Multiply";
            ctor fn New_0();
            ctor fn New_Vertex1(vertex: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>);
            inst fn Normalize();
            static fn SetMesh(mesh: __il::Gc<crate::UnityEngine::Mesh>, vertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::Vertex>>>);
            static fn Subtract_Vertex0(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, b: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex> = "Subtract";
            inst fn Subtract_Vertex1(b: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) = "Subtract";
            inst fn ToString(args: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Vertex1(vertex: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) = ".ctor";
            inst fn get_attributes() -> crate::UnityEngine::ProBuilder::MeshArrays;
            inst fn get_color() -> crate::UnityEngine::Color;
            inst fn get_hasColor() -> bool;
            inst fn get_hasNormal() -> bool;
            inst fn get_hasPosition() -> bool;
            inst fn get_hasTangent() -> bool;
            inst fn get_hasUV0() -> bool;
            inst fn get_hasUV2() -> bool;
            inst fn get_hasUV3() -> bool;
            inst fn get_hasUV4() -> bool;
            inst fn get_normal() -> crate::UnityEngine::Vector3;
            inst fn get_position() -> crate::UnityEngine::Vector3;
            inst fn get_tangent() -> crate::UnityEngine::Vector4;
            inst fn get_uv0() -> crate::UnityEngine::Vector2;
            inst fn get_uv2() -> crate::UnityEngine::Vector2;
            inst fn get_uv3() -> crate::UnityEngine::Vector4;
            inst fn get_uv4() -> crate::UnityEngine::Vector4;
            static fn op_Addition(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, b: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex>;
            static fn op_Division(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, value: f32) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex>;
            static fn op_Equality(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, b: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) -> bool;
            static fn op_Inequality(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, b: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) -> bool;
            static fn op_Multiply(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, value: f32) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex>;
            static fn op_Subtraction(a: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>, b: __il::Gc<crate::UnityEngine::ProBuilder::Vertex>) -> __il::Gc<crate::UnityEngine::ProBuilder::Vertex>;
            inst fn set_color(value: crate::UnityEngine::Color);
            inst fn set_hasColor(value: bool);
            inst fn set_hasNormal(value: bool);
            inst fn set_hasPosition(value: bool);
            inst fn set_hasTangent(value: bool);
            inst fn set_hasUV0(value: bool);
            inst fn set_hasUV2(value: bool);
            inst fn set_hasUV3(value: bool);
            inst fn set_hasUV4(value: bool);
            inst fn set_normal(value: crate::UnityEngine::Vector3);
            inst fn set_position(value: crate::UnityEngine::Vector3);
            inst fn set_tangent(value: crate::UnityEngine::Vector4);
            inst fn set_uv0(value: crate::UnityEngine::Vector2);
            inst fn set_uv2(value: crate::UnityEngine::Vector2);
            inst fn set_uv3(value: crate::UnityEngine::Vector4);
            inst fn set_uv4(value: crate::UnityEngine::Vector4);
        }
    }
}
