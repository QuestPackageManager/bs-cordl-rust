use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+FixedString32Bytes")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedString32Bytes", feature = "Unity+Collections+FixedString32Bytes")]
    struct FixedString32Bytes {
        implements {
            crate::System::IComparable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString128Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString32Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString4096Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString512Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString64Bytes>,
            crate::System::IEquatable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString128Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString32Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString4096Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString512Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString64Bytes>,
            crate::Unity::Collections::IIndexable_1<u8>,
            crate::Unity::Collections::INativeList_1<u8>,
            crate::Unity::Collections::IUTF8Bytes,
        }
        fields {
            pub utf8LengthInBytes: u16,
            pub bytes: crate::Unity::Collections::FixedBytes30,
        }
        consts {
            utf8MaxLengthInBytes: u16 = 29u16;
        }
        types {
            #[cfg(feature = "Unity+Collections+FixedString32Bytes+Enumerator")]
            pub Enumerator = crate::Unity::Collections::FixedString32Bytes_Enumerator;
        }
        methods {
            inst fn Add(value: __il::ByRef<u8>);
            inst fn AsFixedList() -> crate::Unity::Collections::FixedList32Bytes_1<u8> as __il::ByRefMut<crate::Unity::Collections::FixedList32Bytes_1<u8>>;
            inst fn CheckCapacityInRange(capacity: i32);
            static fn CheckCopyError(error: crate::Unity::Collections::CopyError, source: __il::Gc<__il::Il2CppString>);
            static fn CheckFormatError(error: crate::Unity::Collections::FormatError);
            inst fn CheckIndexInRange(index: i32);
            inst fn CheckLengthInRange(length: i32);
            inst fn Clear();
            inst fn CompareTo_FixedString128Bytes3(other: crate::Unity::Collections::FixedString128Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString32Bytes1(other: crate::Unity::Collections::FixedString32Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString4096Bytes5(other: crate::Unity::Collections::FixedString4096Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString512Bytes4(other: crate::Unity::Collections::FixedString512Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString64Bytes2(other: crate::Unity::Collections::FixedString64Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppString0(other: __il::Gc<__il::Il2CppString>) -> i32 = "CompareTo";
            inst fn ElementAt(index: i32) -> u8 as __il::ByRefMut<u8>;
            inst fn Equals_FixedString128Bytes3(other: crate::Unity::Collections::FixedString128Bytes) -> bool = "Equals";
            inst fn Equals_FixedString32Bytes1(other: crate::Unity::Collections::FixedString32Bytes) -> bool = "Equals";
            inst fn Equals_FixedString4096Bytes5(other: crate::Unity::Collections::FixedString4096Bytes) -> bool = "Equals";
            inst fn Equals_FixedString512Bytes4(other: crate::Unity::Collections::FixedString512Bytes) -> bool = "Equals";
            inst fn Equals_FixedString64Bytes2(other: crate::Unity::Collections::FixedString64Bytes) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject6(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Il2CppString0(other: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            inst fn GetEnumerator() -> crate::Unity::Collections::FixedString32Bytes_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetUnsafePtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn Initialize_ByRef3(other: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> crate::Unity::Collections::FormatError = "Initialize";
            inst fn Initialize_ByRef4(other: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>) -> crate::Unity::Collections::FormatError = "Initialize";
            inst fn Initialize_ByRef5(other: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>) -> crate::Unity::Collections::FormatError = "Initialize";
            inst fn Initialize_ByRef6(other: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>) -> crate::Unity::Collections::FormatError = "Initialize";
            inst fn Initialize_ByRef7(other: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>) -> crate::Unity::Collections::FormatError = "Initialize";
            inst fn Initialize_Il2CppObject_i32_2(srcBytes: __il::Gc<__il::Il2CppObject>, srcLength: i32) -> crate::Unity::Collections::FormatError = "Initialize";
            inst fn Initialize_Il2CppString0(source: __il::Gc<__il::Il2CppString>) -> crate::Unity::Collections::CopyError = "Initialize";
            inst fn Initialize_Unicode_Rune_i32_1(rune: crate::Unity::Collections::Unicode_Rune, count: i32) -> crate::Unity::Collections::FormatError = "Initialize";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryResize(newLength: i32, clearOptions: crate::Unity::Collections::NativeArrayOptions) -> bool;
            inst fn _ctor_ByRef3(other: __il::ByRef<crate::Unity::Collections::LowLevel::Unsafe::UnsafeText>) = ".ctor";
            inst fn _ctor_ByRef4(other: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) = ".ctor";
            inst fn _ctor_ByRef5(other: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>) = ".ctor";
            inst fn _ctor_ByRef6(other: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>) = ".ctor";
            inst fn _ctor_ByRef7(other: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>) = ".ctor";
            inst fn _ctor_ByRef8(other: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>) = ".ctor";
            inst fn _ctor_Il2CppString0(source: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_NativeText_ReadOnly2(other: crate::Unity::Collections::NativeText_ReadOnly) = ".ctor";
            inst fn _ctor_Unicode_Rune_i32_1(rune: crate::Unity::Collections::Unicode_Rune, count: i32) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> u8;
            inst fn get_Length() -> i32;
            static fn get_UTF8MaxLengthInBytes() -> i32;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality_ByRef0(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef1(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef2(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef3(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef4(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>) -> bool = "op_Equality";
            static fn op_Equality_Il2CppString5(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::Gc<__il::Il2CppString>) -> bool = "op_Equality";
            static fn op_Implicit_ByRef0(fs: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> crate::Unity::Collections::FixedString64Bytes = "op_Implicit";
            static fn op_Implicit_ByRef1(fs: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> crate::Unity::Collections::FixedString128Bytes = "op_Implicit";
            static fn op_Implicit_ByRef2(fs: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> crate::Unity::Collections::FixedString512Bytes = "op_Implicit";
            static fn op_Implicit_ByRef3(fs: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> crate::Unity::Collections::FixedString4096Bytes = "op_Implicit";
            static fn op_Implicit_Il2CppString4(b: __il::Gc<__il::Il2CppString>) -> crate::Unity::Collections::FixedString32Bytes = "op_Implicit";
            static fn op_Inequality_ByRef0(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef1(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef2(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef3(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef4(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_Il2CppString5(a: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, b: __il::Gc<__il::Il2CppString>) -> bool = "op_Inequality";
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: u8);
            inst fn set_Length(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+FixedString32Bytes+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "FixedString32Bytes/Enumerator", feature = "Unity+Collections+FixedString32Bytes+Enumerator")]
    struct FixedString32Bytes_Enumerator {
        implements {
            crate::System::Collections::IEnumerator,
        }
        fields {
            pub target: crate::Unity::Collections::FixedString32Bytes,
            pub offset: i32,
            pub current: crate::Unity::Collections::Unicode_Rune,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor(other: crate::Unity::Collections::FixedString32Bytes) = ".ctor";
            inst fn get_Current() -> crate::Unity::Collections::Unicode_Rune;
        }
    }
}
