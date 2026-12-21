use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+BitArray")]
cordl_type! {
    #[il2cpp("System.Collections", "BitArray", feature = "System+Collections+BitArray")]
    class BitArray: __il::Il2CppObject {
        implements {
            crate::System::Collections::ICollection,
            crate::System::Collections::IEnumerable,
            crate::System::ICloneable,
        }
        fields {
            pub m_array: __il::Gc<__il::Il2CppArray<i32>>,
            pub m_length: i32,
            pub _version: i32,
            pub _syncRoot: __il::Gc<__il::Il2CppObject>,
        }
        types {
            #[cfg(feature = "System+Collections+BitArray+BitArrayEnumeratorSimple")]
            pub BitArrayEnumeratorSimple = crate::System::Collections::BitArray_BitArrayEnumeratorSimple;
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            inst fn CopyTo(array: __il::Gc<crate::System::Array>, index: i32);
            inst fn Get(index: i32) -> bool;
            static fn GetArrayLength(n: i32, div: i32) -> i32;
            inst fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New_BitArray2(bits: __il::Gc<crate::System::Collections::BitArray>);
            ctor fn New_i32_0(length: i32);
            ctor fn New_i32__cordl_bool1(length: i32, defaultValue: bool);
            inst fn Or(value: __il::Gc<crate::System::Collections::BitArray>) -> __il::Gc<crate::System::Collections::BitArray>;
            inst fn Set(index: i32, value: bool);
            inst fn SetAll(value: bool);
            inst fn _ctor_BitArray2(bits: __il::Gc<crate::System::Collections::BitArray>) = ".ctor";
            inst fn _ctor_i32_0(length: i32) = ".ctor";
            inst fn _ctor_i32__cordl_bool1(length: i32, defaultValue: bool) = ".ctor";
            inst fn get_Count() -> i32;
            inst fn get_IsSynchronized() -> bool;
            inst fn get_Item(index: i32) -> bool;
            inst fn get_Length() -> i32;
            inst fn get_SyncRoot() -> __il::Gc<__il::Il2CppObject>;
            inst fn set_Item(index: i32, value: bool);
            inst fn set_Length(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_System+Collections+BitArray+BitArrayEnumeratorSimple")]
cordl_type! {
    #[il2cpp("System.Collections", "BitArray/BitArrayEnumeratorSimple", feature = "System+Collections+BitArray+BitArrayEnumeratorSimple")]
    class BitArray_BitArrayEnumeratorSimple: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
            crate::System::ICloneable,
        }
        fields {
            pub bitarray: __il::Gc<crate::System::Collections::BitArray>,
            pub index: i32,
            pub version: i32,
            pub currentElement: bool,
        }
        methods {
            inst fn Clone() -> __il::Gc<__il::Il2CppObject>;
            virtual(8) fn MoveNext() -> bool;
            ctor fn New(bitarray: __il::Gc<crate::System::Collections::BitArray>);
            inst fn Reset();
            inst fn _ctor(bitarray: __il::Gc<crate::System::Collections::BitArray>) = ".ctor";
            virtual(9) fn get_Current() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
