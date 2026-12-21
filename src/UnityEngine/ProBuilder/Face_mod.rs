use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+Face")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "Face", feature = "UnityEngine+ProBuilder+Face")]
    class Face: __il::Il2CppObject {
        fields {
            pub m_Indexes: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_SmoothingGroup: i32,
            pub m_Uv: crate::UnityEngine::ProBuilder::AutoUnwrapSettings,
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_SubmeshIndex: i32,
            pub m_ManualUV: bool,
            pub elementGroup: i32,
            pub m_TextureGroup: i32,
            pub m_DistinctIndexes: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_Edges: __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>,
        }
        methods {
            inst fn CacheDistinctIndexes() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn CacheEdges() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>;
            inst fn Contains(a: i32, b: i32, c: i32) -> bool;
            inst fn CopyFrom(other: __il::Gc<crate::UnityEngine::ProBuilder::Face>);
            static fn GetDistinctIndices(faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            static fn GetIndices(faces: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::UnityEngine::ProBuilder::Face>>>, indices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>);
            inst fn InvalidateCache();
            inst fn IsQuad() -> bool;
            ctor fn New_0();
            ctor fn New_Face4(other: __il::Gc<crate::UnityEngine::ProBuilder::Face>);
            ctor fn New_IEnumerable_1_1(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            ctor fn New_IEnumerable_1_i32_AutoUnwrapSettings_i32_i32_i32__cordl_bool3(triangles: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, submeshIndex: i32, u: crate::UnityEngine::ProBuilder::AutoUnwrapSettings, smoothing: i32, texture: i32, element: i32, manualUVs: bool);
            ctor fn New_Il2CppArray_Material_AutoUnwrapSettings_i32_i32_i32__cordl_bool2(triangles: __il::Gc<__il::Il2CppArray<i32>>, m: __il::Gc<crate::UnityEngine::Material>, u: crate::UnityEngine::ProBuilder::AutoUnwrapSettings, smoothing: i32, texture: i32, element: i32, manualUVs: bool);
            inst fn Reverse();
            inst fn SetIndexes(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn ShiftIndexes(offset: i32);
            inst fn ShiftIndexesToZero();
            inst fn SmallestIndexValue() -> i32;
            inst fn ToQuad() -> __il::Gc<__il::Il2CppArray<i32>>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryGetNextEdge(source: crate::UnityEngine::ProBuilder::Edge, index: i32, nextEdge: __il::ByRefMut<crate::UnityEngine::ProBuilder::Edge>, nextIndex: __il::ByRefMut<i32>) -> bool;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Face4(other: __il::Gc<crate::UnityEngine::ProBuilder::Face>) = ".ctor";
            inst fn _ctor_IEnumerable_1_1(indices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) = ".ctor";
            inst fn _ctor_IEnumerable_1_i32_AutoUnwrapSettings_i32_i32_i32__cordl_bool3(triangles: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>, submeshIndex: i32, u: crate::UnityEngine::ProBuilder::AutoUnwrapSettings, smoothing: i32, texture: i32, element: i32, manualUVs: bool) = ".ctor";
            inst fn _ctor_Il2CppArray_Material_AutoUnwrapSettings_i32_i32_i32__cordl_bool2(triangles: __il::Gc<__il::Il2CppArray<i32>>, m: __il::Gc<crate::UnityEngine::Material>, u: crate::UnityEngine::ProBuilder::AutoUnwrapSettings, smoothing: i32, texture: i32, element: i32, manualUVs: bool) = ".ctor";
            inst fn get_Item(i: i32) -> i32;
            inst fn get_distinctIndexes() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<i32>>;
            inst fn get_distinctIndexesInternal() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_edges() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<crate::UnityEngine::ProBuilder::Edge>>;
            inst fn get_edgesInternal() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::ProBuilder::Edge>>;
            inst fn get_indexes() -> __il::Gc<crate::System::Collections::ObjectModel::ReadOnlyCollection_1<i32>>;
            inst fn get_indexesInternal() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_manualUV() -> bool;
            inst fn get_material() -> __il::Gc<crate::UnityEngine::Material>;
            inst fn get_smoothingGroup() -> i32;
            inst fn get_submeshIndex() -> i32;
            inst fn get_textureGroup() -> i32;
            inst fn get_uv() -> crate::UnityEngine::ProBuilder::AutoUnwrapSettings;
            inst fn set_indexesInternal(value: __il::Gc<__il::Il2CppArray<i32>>);
            inst fn set_manualUV(value: bool);
            inst fn set_material(value: __il::Gc<crate::UnityEngine::Material>);
            inst fn set_smoothingGroup(value: i32);
            inst fn set_submeshIndex(value: i32);
            inst fn set_textureGroup(value: i32);
            inst fn set_uv(value: crate::UnityEngine::ProBuilder::AutoUnwrapSettings);
        }
    }
}
