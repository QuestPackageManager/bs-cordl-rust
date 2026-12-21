use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+ArrayList+ReadOnlyArrayList")]
cordl_type! {
    #[il2cpp("System.Collections", "ArrayList/ReadOnlyArrayList", feature = "System+Collections+ArrayList+ReadOnlyArrayList")]
    class ArrayList_ReadOnlyArrayList: crate::System::Collections::ArrayList {
        fields {
            pub _list: __il::Gc<crate::System::Collections::ArrayList>,
        }
        methods {
            virtual(29) fn Add(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(30) fn AddRange(c: __il::Gc<crate::System::Collections::ICollection>);
            virtual(31) fn Clear();
            virtual(32) fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(33) fn Contains(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(35) fn CopyTo_Array_i32_0(array: __il::Gc<crate::System::Array>, index: i32) = "CopyTo";
            virtual(36) fn CopyTo_i32_Array_i32_i32_1(index: i32, array: __il::Gc<crate::System::Array>, arrayIndex: i32, count: i32) = "CopyTo";
            virtual(37) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            virtual(38) fn IndexOf(value: __il::Gc<__il::Il2CppObject>) -> i32;
            virtual(39) fn Insert(index: i32, obj: __il::Gc<__il::Il2CppObject>);
            virtual(40) fn InsertRange(index: i32, c: __il::Gc<crate::System::Collections::ICollection>);
            ctor fn New(l: __il::Gc<crate::System::Collections::ArrayList>);
            virtual(41) fn Remove(value: __il::Gc<__il::Il2CppObject>);
            virtual(42) fn RemoveAt(index: i32);
            virtual(43) fn RemoveRange(index: i32, count: i32);
            virtual(45) fn Reverse(index: i32, count: i32);
            virtual(47) fn Sort(index: i32, count: i32, comparer: __il::Gc<crate::System::Collections::IComparer>);
            virtual(48) fn ToArray_0() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>> = "ToArray";
            virtual(49) fn ToArray_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Array> = "ToArray";
            inst fn _ctor(l: __il::Gc<crate::System::Collections::ArrayList>) = ".ctor";
            virtual(22) fn get_Count() -> i32;
            virtual(23) fn get_IsFixedSize() -> bool;
            virtual(24) fn get_IsReadOnly() -> bool;
            virtual(25) fn get_IsSynchronized() -> bool;
            virtual(27) fn get_Item(index: i32) -> __il::Gc<__il::Il2CppObject>;
            virtual(26) fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            virtual(21) fn set_Capacity(value: i32);
            virtual(28) fn set_Item(index: i32, value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
