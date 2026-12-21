use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+SharedVertex")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "SharedVertex", feature = "UnityEngine+ProBuilder+SharedVertex")]
    class SharedVertex: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<i32>,
            crate::System::Collections::Generic::IEnumerable_1<i32>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub m_Vertices: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            inst fn Add(item: i32);
            inst fn Clear();
            inst fn Contains(item: i32) -> bool;
            inst fn CopyTo(array: __il::Gc<__il::Il2CppArray<i32>>, arrayIndex: i32);
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<i32>>;
            static fn GetSharedVertexLookup(sharedVertices: __il::Gc<crate::System::Collections::Generic::IList_1<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>, lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>);
            static fn GetSharedVerticesWithPositions(positions: __il::Gc<crate::System::Collections::Generic::IList_1<crate::UnityEngine::Vector3>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>;
            ctor fn New_IEnumerable_1_0(indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            ctor fn New_SharedVertex1(sharedVertex: __il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>);
            inst fn Remove(item: i32) -> bool;
            static fn RemoveAndShift(lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>, remove: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>;
            static fn SetCoincident(lookup: __il::ByRefMut<__il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>>, vertices: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>);
            inst fn ShiftIndexes(offset: i32);
            static fn SortedRemoveAndShift(lookup: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, i32>>, remove: __il::Gc<crate::System::Collections::Generic::List_1<i32>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>>;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            static fn ToSharedVertices_IEnumerable_1_0(lookup: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<crate::System::Collections::Generic::KeyValuePair_2<i32, i32>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>> = "ToSharedVertices";
            static fn ToSharedVertices_List_1_1(list: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Collections::Generic::List_1<i32>>>>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>>> = "ToSharedVertices";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_IEnumerable_1_0(indexes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<i32>>) = ".ctor";
            inst fn _ctor_SharedVertex1(sharedVertex: __il::Gc<crate::UnityEngine::ProBuilder::SharedVertex>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_Item(i: i32) -> i32;
            inst fn get_arrayInternal() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn set_Item(i: i32, value: i32);
        }
    }
}
