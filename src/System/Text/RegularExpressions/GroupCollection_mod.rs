use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+GroupCollection")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "GroupCollection", feature = "System+Text+RegularExpressions+GroupCollection")]
    class GroupCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Text::RegularExpressions::Group>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Text::RegularExpressions::Group>>,
            crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Text::RegularExpressions::Group>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::System::Text::RegularExpressions::Group>>,
            crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Text::RegularExpressions::Group>>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub _match: __il::Gc<crate::System::Text::RegularExpressions::Match>,
            pub _captureMap: __il::Gc<crate::System::Collections::Hashtable>,
            pub _groups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Text::RegularExpressions::Group>>>,
        }
        types {
            #[cfg(feature = "System+Text+RegularExpressions+GroupCollection+Enumerator")]
            pub Enumerator = crate::System::Text::RegularExpressions::GroupCollection_Enumerator;
        }
        methods {
            inst fn CopyTo_Array0(array: __il::Gc<crate::System::Array>, arrayIndex: i32) = "CopyTo";
            inst fn CopyTo_Il2CppArray1(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Text::RegularExpressions::Group>>>, arrayIndex: i32) = "CopyTo";
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetGroup(groupnum: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Group>;
            inst fn GetGroupImpl(groupnum: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Group>;
            ctor fn New_1();
            ctor fn New_Match_Hashtable0(_cordl_match: __il::Gc<crate::System::Text::RegularExpressions::Match>, caps: __il::Gc<crate::System::Collections::Hashtable>);
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Group__Add(item: __il::Gc<crate::System::Text::RegularExpressions::Group>) = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Group>.Add";
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Group__Clear() = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Group>.Clear";
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Group__Contains(item: __il::Gc<crate::System::Text::RegularExpressions::Group>) -> bool = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Group>.Contains";
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Group__Remove(item: __il::Gc<crate::System::Text::RegularExpressions::Group>) -> bool = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Group>.Remove";
            inst fn System_Collections_Generic_IEnumerable_System_Text_RegularExpressions_Group__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Text::RegularExpressions::Group>>> = "System.Collections.Generic.IEnumerable<System.Text.RegularExpressions.Group>.GetEnumerator";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Group__IndexOf(item: __il::Gc<crate::System::Text::RegularExpressions::Group>) -> i32 = "System.Collections.Generic.IList<System.Text.RegularExpressions.Group>.IndexOf";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Group__Insert(index: i32, item: __il::Gc<crate::System::Text::RegularExpressions::Group>) = "System.Collections.Generic.IList<System.Text.RegularExpressions.Group>.Insert";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Group__RemoveAt(index: i32) = "System.Collections.Generic.IList<System.Text.RegularExpressions.Group>.RemoveAt";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Group__get_Item(index: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Group> = "System.Collections.Generic.IList<System.Text.RegularExpressions.Group>.get_Item";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Group__set_Item(index: i32, value: __il::Gc<crate::System::Text::RegularExpressions::Group>) = "System.Collections.Generic.IList<System.Text.RegularExpressions.Group>.set_Item";
            inst fn System_Collections_IList_Add(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.Add";
            inst fn System_Collections_IList_Clear() = "System.Collections.IList.Clear";
            inst fn System_Collections_IList_Contains(value: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IList.Contains";
            inst fn System_Collections_IList_IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IList.IndexOf";
            inst fn System_Collections_IList_Insert(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Insert";
            inst fn System_Collections_IList_Remove(value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.Remove";
            inst fn System_Collections_IList_RemoveAt(index: i32) = "System.Collections.IList.RemoveAt";
            inst fn System_Collections_IList_get_IsFixedSize() -> bool = "System.Collections.IList.get_IsFixedSize";
            inst fn System_Collections_IList_get_Item(index: i32) -> __il::Gc<__il::Il2CppObject> = "System.Collections.IList.get_Item";
            inst fn System_Collections_IList_set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>) = "System.Collections.IList.set_Item";
            inst fn _ctor_1() = ".ctor";
            inst fn _ctor_Match_Hashtable0(_cordl_match: __il::Gc<crate::System::Text::RegularExpressions::Match>, caps: __il::Gc<crate::System::Collections::Hashtable>) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item_Il2CppString1(groupname: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Text::RegularExpressions::Group> = "get_Item";
            inst fn get_Item_i32_0(groupnum: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Group> = "get_Item";
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+GroupCollection+Enumerator")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "GroupCollection/Enumerator", feature = "System+Text+RegularExpressions+GroupCollection+Enumerator")]
    class GroupCollection_Enumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Text::RegularExpressions::Group>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _collection: __il::Gc<crate::System::Text::RegularExpressions::GroupCollection>,
            pub _index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(collection: __il::Gc<crate::System::Text::RegularExpressions::GroupCollection>);
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(collection: __il::Gc<crate::System::Text::RegularExpressions::GroupCollection>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Text::RegularExpressions::Group>;
        }
    }
}
