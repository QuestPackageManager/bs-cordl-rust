use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+MatchCollection")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "MatchCollection", feature = "System+Text+RegularExpressions+MatchCollection")]
    class MatchCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Text::RegularExpressions::Match>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Text::RegularExpressions::Match>>,
            crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Text::RegularExpressions::Match>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::System::Text::RegularExpressions::Match>>,
            crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Text::RegularExpressions::Match>>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub _regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>,
            pub _matches: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Text::RegularExpressions::Match>>>,
            pub _done: bool,
            pub _input: __il::Gc<__il::Il2CppString>,
            pub _beginning: i32,
            pub _length: i32,
            pub _startat: i32,
            pub _prevlen: i32,
        }
        types {
            #[cfg(feature = "System+Text+RegularExpressions+MatchCollection+Enumerator")]
            pub Enumerator = crate::System::Text::RegularExpressions::MatchCollection_Enumerator;
        }
        methods {
            inst fn CopyTo_Array0(array: __il::Gc<crate::System::Array>, arrayIndex: i32) = "CopyTo";
            inst fn CopyTo_Il2CppArray1(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Text::RegularExpressions::Match>>>, arrayIndex: i32) = "CopyTo";
            inst fn EnsureInitialized();
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetMatch(i: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Match>;
            ctor fn New_1();
            ctor fn New_Regex_Il2CppString_i32_i32_i32_0(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, input: __il::Gc<__il::Il2CppString>, beginning: i32, length: i32, startat: i32);
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Match__Add(item: __il::Gc<crate::System::Text::RegularExpressions::Match>) = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Match>.Add";
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Match__Clear() = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Match>.Clear";
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Match__Contains(item: __il::Gc<crate::System::Text::RegularExpressions::Match>) -> bool = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Match>.Contains";
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Match__Remove(item: __il::Gc<crate::System::Text::RegularExpressions::Match>) -> bool = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Match>.Remove";
            inst fn System_Collections_Generic_IEnumerable_System_Text_RegularExpressions_Match__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Text::RegularExpressions::Match>>> = "System.Collections.Generic.IEnumerable<System.Text.RegularExpressions.Match>.GetEnumerator";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Match__IndexOf(item: __il::Gc<crate::System::Text::RegularExpressions::Match>) -> i32 = "System.Collections.Generic.IList<System.Text.RegularExpressions.Match>.IndexOf";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Match__Insert(index: i32, item: __il::Gc<crate::System::Text::RegularExpressions::Match>) = "System.Collections.Generic.IList<System.Text.RegularExpressions.Match>.Insert";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Match__RemoveAt(index: i32) = "System.Collections.Generic.IList<System.Text.RegularExpressions.Match>.RemoveAt";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Match__get_Item(index: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Match> = "System.Collections.Generic.IList<System.Text.RegularExpressions.Match>.get_Item";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Match__set_Item(index: i32, value: __il::Gc<crate::System::Text::RegularExpressions::Match>) = "System.Collections.Generic.IList<System.Text.RegularExpressions.Match>.set_Item";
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
            inst fn _ctor_Regex_Il2CppString_i32_i32_i32_0(regex: __il::Gc<crate::System::Text::RegularExpressions::Regex>, input: __il::Gc<__il::Il2CppString>, beginning: i32, length: i32, startat: i32) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_IsSynchronized() -> bool;
            virtual(35) fn get_Item(i: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Match>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+MatchCollection+Enumerator")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "MatchCollection/Enumerator", feature = "System+Text+RegularExpressions+MatchCollection+Enumerator")]
    class MatchCollection_Enumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Text::RegularExpressions::Match>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _collection: __il::Gc<crate::System::Text::RegularExpressions::MatchCollection>,
            pub _index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(collection: __il::Gc<crate::System::Text::RegularExpressions::MatchCollection>);
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(collection: __il::Gc<crate::System::Text::RegularExpressions::MatchCollection>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Text::RegularExpressions::Match>;
        }
    }
}
