use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+CaptureCollection")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "CaptureCollection", feature = "System+Text+RegularExpressions+CaptureCollection")]
    class CaptureCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Text::RegularExpressions::Capture>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Text::RegularExpressions::Capture>>,
            crate::System::Collections::Generic::IList_1<__il::Gc<crate::System::Text::RegularExpressions::Capture>>,
            crate::System::Collections::Generic::IReadOnlyCollection_1<__il::Gc<crate::System::Text::RegularExpressions::Capture>>,
            crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::System::Text::RegularExpressions::Capture>>,
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::Collections::IList,
        }
        fields {
            pub _group: __il::Gc<crate::System::Text::RegularExpressions::Group>,
            pub _capcount: i32,
            pub _captures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Text::RegularExpressions::Capture>>>,
        }
        types {
            #[cfg(feature = "System+Text+RegularExpressions+CaptureCollection+Enumerator")]
            pub Enumerator = crate::System::Text::RegularExpressions::CaptureCollection_Enumerator;
        }
        methods {
            inst fn CopyTo_Array0(array: __il::Gc<crate::System::Array>, arrayIndex: i32) = "CopyTo";
            inst fn CopyTo_Il2CppArray1(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Text::RegularExpressions::Capture>>>, arrayIndex: i32) = "CopyTo";
            inst fn ForceInitialized();
            inst fn GetCapture(i: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Capture>;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Capture__Add(item: __il::Gc<crate::System::Text::RegularExpressions::Capture>) = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Capture>.Add";
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Capture__Clear() = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Capture>.Clear";
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Capture__Contains(item: __il::Gc<crate::System::Text::RegularExpressions::Capture>) -> bool = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Capture>.Contains";
            inst fn System_Collections_Generic_ICollection_System_Text_RegularExpressions_Capture__Remove(item: __il::Gc<crate::System::Text::RegularExpressions::Capture>) -> bool = "System.Collections.Generic.ICollection<System.Text.RegularExpressions.Capture>.Remove";
            inst fn System_Collections_Generic_IEnumerable_System_Text_RegularExpressions_Capture__GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Text::RegularExpressions::Capture>>> = "System.Collections.Generic.IEnumerable<System.Text.RegularExpressions.Capture>.GetEnumerator";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Capture__IndexOf(item: __il::Gc<crate::System::Text::RegularExpressions::Capture>) -> i32 = "System.Collections.Generic.IList<System.Text.RegularExpressions.Capture>.IndexOf";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Capture__Insert(index: i32, item: __il::Gc<crate::System::Text::RegularExpressions::Capture>) = "System.Collections.Generic.IList<System.Text.RegularExpressions.Capture>.Insert";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Capture__RemoveAt(index: i32) = "System.Collections.Generic.IList<System.Text.RegularExpressions.Capture>.RemoveAt";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Capture__get_Item(index: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Capture> = "System.Collections.Generic.IList<System.Text.RegularExpressions.Capture>.get_Item";
            inst fn System_Collections_Generic_IList_System_Text_RegularExpressions_Capture__set_Item(index: i32, value: __il::Gc<crate::System::Text::RegularExpressions::Capture>) = "System.Collections.Generic.IList<System.Text.RegularExpressions.Capture>.set_Item";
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
            inst fn _ctor() = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsReadOnly() -> bool;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(i: i32) -> __il::Gc<crate::System::Text::RegularExpressions::Capture>;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Text+RegularExpressions+CaptureCollection+Enumerator")]
cordl_type! {
    #[il2cpp("System.Text.RegularExpressions", "CaptureCollection/Enumerator", feature = "System+Text+RegularExpressions+CaptureCollection+Enumerator")]
    class CaptureCollection_Enumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Text::RegularExpressions::Capture>>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub _collection: __il::Gc<crate::System::Text::RegularExpressions::CaptureCollection>,
            pub _index: i32,
        }
        methods {
            inst fn MoveNext() -> bool;
            ctor fn New(collection: __il::Gc<crate::System::Text::RegularExpressions::CaptureCollection>);
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn System_IDisposable_Dispose() = "System.IDisposable.Dispose";
            inst fn _ctor(collection: __il::Gc<crate::System::Text::RegularExpressions::CaptureCollection>) = ".ctor";
            inst fn get_Current() -> __il::Gc<crate::System::Text::RegularExpressions::Capture>;
        }
    }
}
