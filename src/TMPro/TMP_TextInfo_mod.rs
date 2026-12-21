use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_TextInfo")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_TextInfo", feature = "TMPro+TMP_TextInfo")]
    class TMP_TextInfo: __il::Il2CppObject {
        fields {
            pub textComponent: __il::Gc<crate::TMPro::TMP_Text>,
            pub characterCount: i32,
            pub spriteCount: i32,
            pub spaceCount: i32,
            pub wordCount: i32,
            pub linkCount: i32,
            pub lineCount: i32,
            pub pageCount: i32,
            pub materialCount: i32,
            pub characterInfo: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_CharacterInfo>>,
            pub wordInfo: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_WordInfo>>,
            pub linkInfo: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_LinkInfo>>,
            pub lineInfo: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_LineInfo>>,
            pub pageInfo: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_PageInfo>>,
            pub meshInfo: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_MeshInfo>>,
            pub m_CachedMeshInfo: __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_MeshInfo>>,
        }
        methods {
            inst fn Clear();
            inst fn ClearAllData();
            inst fn ClearAllMeshInfo();
            inst fn ClearLineInfo();
            inst fn ClearMeshInfo(updateMesh: bool);
            inst fn ClearPageInfo();
            inst fn ClearUnusedVertices(materials: __il::Gc<__il::Il2CppArray<crate::TMPro::MaterialReference>>);
            inst fn CopyMeshInfoVertexData() -> __il::Gc<__il::Il2CppArray<crate::TMPro::TMP_MeshInfo>>;
            ctor fn New_0();
            ctor fn New_TMP_Text2(textComponent: __il::Gc<crate::TMPro::TMP_Text>);
            ctor fn New_i32_1(characterCount: i32);
            inst fn ResetVertexLayout(isVolumetric: bool);
            static fn Resize_ByRefMut_i32_0<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, _cordl_size: i32) = "Resize";
            static fn Resize__cordl_bool1<T>(array: __il::ByRefMut<__il::Gc<__il::Il2CppArray<T>>>, _cordl_size: i32, isBlockAllocated: bool) = "Resize";
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_TMP_Text2(textComponent: __il::Gc<crate::TMPro::TMP_Text>) = ".ctor";
            inst fn _ctor_i32_1(characterCount: i32) = ".ctor";
        }
    }
}
