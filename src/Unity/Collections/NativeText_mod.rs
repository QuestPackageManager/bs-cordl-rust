use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeText")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeText", feature = "Unity+Collections+NativeText")]
    struct NativeText {
        implements {
            crate::System::IComparable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString128Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString32Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString4096Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString512Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString64Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::NativeText>,
            crate::System::IDisposable,
            crate::System::IEquatable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString128Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString32Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString4096Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString512Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString64Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::NativeText>,
            crate::Unity::Collections::IIndexable_1<u8>,
            crate::Unity::Collections::INativeDisposable,
            crate::Unity::Collections::INativeList_1<u8>,
            crate::Unity::Collections::IUTF8Bytes,
        }
        fields {
            pub m_Data: __il::Gc<__il::Il2CppObject>,
        }
        consts {
            MaxCapacity: i32 = 2147483646i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeText+Enumerator")]
            pub Enumerator = crate::Unity::Collections::NativeText_Enumerator;
            #[cfg(feature = "Unity+Collections+NativeText+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::NativeText_ReadOnly;
        }
        methods {
            inst fn Add(value: __il::ByRef<u8>);
            inst fn AsReadOnly() -> crate::Unity::Collections::NativeText_ReadOnly;
            inst fn CheckIndexInRange(index: i32);
            static fn CheckNull(dataPtr: __il::Gc<__il::Il2CppObject>);
            inst fn CheckRead();
            inst fn CheckWrite();
            inst fn CheckWriteAndBumpSecondaryVersion();
            inst fn Clear();
            inst fn CompareTo_FixedString128Bytes5(other: crate::Unity::Collections::FixedString128Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString32Bytes3(other: crate::Unity::Collections::FixedString32Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString4096Bytes7(other: crate::Unity::Collections::FixedString4096Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString512Bytes6(other: crate::Unity::Collections::FixedString512Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString64Bytes4(other: crate::Unity::Collections::FixedString64Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppString2(other: __il::Gc<__il::Il2CppString>) -> i32 = "CompareTo";
            inst fn CompareTo_NativeText0(other: crate::Unity::Collections::NativeText) -> i32 = "CompareTo";
            inst fn CompareTo_NativeText_ReadOnly1(other: crate::Unity::Collections::NativeText_ReadOnly) -> i32 = "CompareTo";
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn ElementAt(index: i32) -> u8 as __il::ByRefMut<u8>;
            inst fn Equals_FixedString128Bytes5(other: crate::Unity::Collections::FixedString128Bytes) -> bool = "Equals";
            inst fn Equals_FixedString32Bytes3(other: crate::Unity::Collections::FixedString32Bytes) -> bool = "Equals";
            inst fn Equals_FixedString4096Bytes7(other: crate::Unity::Collections::FixedString4096Bytes) -> bool = "Equals";
            inst fn Equals_FixedString512Bytes6(other: crate::Unity::Collections::FixedString512Bytes) -> bool = "Equals";
            inst fn Equals_FixedString64Bytes4(other: crate::Unity::Collections::FixedString64Bytes) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject8(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Il2CppString2(other: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            inst fn Equals_NativeText0(other: crate::Unity::Collections::NativeText) -> bool = "Equals";
            inst fn Equals_NativeText_ReadOnly1(other: crate::Unity::Collections::NativeText_ReadOnly) -> bool = "Equals";
            inst fn GetEnumerator() -> crate::Unity::Collections::NativeText_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetUnsafePtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn ThrowCopyError(error: crate::Unity::Collections::CopyError, source: __il::Gc<__il::Il2CppString>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryResize(newLength: i32, clearOptions: crate::Unity::Collections::NativeArrayOptions) -> bool;
            inst fn _ctor_Allocator4(allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_AllocatorManager_AllocatorHandle5(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn _ctor_ByRef_Allocator11(source: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_ByRef_Allocator13(source: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_ByRef_Allocator15(source: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_ByRef_Allocator7(source: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_ByRef_Allocator9(source: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_ByRef_AllocatorManager_AllocatorHandle10(source: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn _ctor_ByRef_AllocatorManager_AllocatorHandle12(source: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn _ctor_ByRef_AllocatorManager_AllocatorHandle14(source: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn _ctor_ByRef_AllocatorManager_AllocatorHandle6(source: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn _ctor_ByRef_AllocatorManager_AllocatorHandle8(source: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn _ctor_Il2CppString_Allocator0(source: __il::Gc<__il::Il2CppString>, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_Il2CppString_AllocatorManager_AllocatorHandle1(source: __il::Gc<__il::Il2CppString>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn _ctor_i32_Allocator2(capacity: i32, allocator: crate::Unity::Collections::Allocator) = ".ctor";
            inst fn _ctor_i32_AllocatorManager_AllocatorHandle3(capacity: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> u8;
            inst fn get_Length() -> i32;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality_ByRef_ByRef0(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef1(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef2(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef3(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef4(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>) -> bool = "op_Equality";
            static fn op_Inequality_ByRef_ByRef0(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef1(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef2(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef3(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef4(a: __il::ByRef<crate::Unity::Collections::NativeText>, b: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>) -> bool = "op_Inequality";
            inst fn set_Capacity(value: i32);
            inst fn set_Item(index: i32, value: u8);
            inst fn set_Length(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeText+Enumerator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeText/Enumerator", feature = "Unity+Collections+NativeText+Enumerator")]
    struct NativeText_Enumerator {
        implements {
            crate::System::Collections::Generic::IEnumerator_1<crate::Unity::Collections::Unicode_Rune>,
            crate::System::Collections::IEnumerator,
            crate::System::IDisposable,
        }
        fields {
            pub target: crate::Unity::Collections::NativeText_ReadOnly,
            pub offset: i32,
            pub current: crate::Unity::Collections::Unicode_Rune,
        }
        methods {
            inst fn Dispose();
            inst fn MoveNext() -> bool;
            inst fn Reset();
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor_NativeText0(source: crate::Unity::Collections::NativeText) = ".ctor";
            inst fn _ctor_NativeText_ReadOnly1(source: crate::Unity::Collections::NativeText_ReadOnly) = ".ctor";
            inst fn get_Current() -> crate::Unity::Collections::Unicode_Rune;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeText+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeText/ReadOnly", feature = "Unity+Collections+NativeText+ReadOnly")]
    struct NativeText_ReadOnly {
        implements {
            crate::System::IComparable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString128Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString32Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString4096Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString512Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::FixedString64Bytes>,
            crate::System::IComparable_1<crate::Unity::Collections::NativeText>,
            crate::System::IEquatable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString128Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString32Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString4096Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString512Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::FixedString64Bytes>,
            crate::System::IEquatable_1<crate::Unity::Collections::NativeText>,
            crate::Unity::Collections::IIndexable_1<u8>,
            crate::Unity::Collections::INativeList_1<u8>,
            crate::Unity::Collections::IUTF8Bytes,
        }
        fields {
            pub m_Data: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            static fn CheckNull(dataPtr: __il::Gc<__il::Il2CppObject>);
            inst fn CheckRead();
            inst fn Clear();
            inst fn CompareTo_FixedString128Bytes5(other: crate::Unity::Collections::FixedString128Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString32Bytes3(other: crate::Unity::Collections::FixedString32Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString4096Bytes7(other: crate::Unity::Collections::FixedString4096Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString512Bytes6(other: crate::Unity::Collections::FixedString512Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_FixedString64Bytes4(other: crate::Unity::Collections::FixedString64Bytes) -> i32 = "CompareTo";
            inst fn CompareTo_Il2CppString0(other: __il::Gc<__il::Il2CppString>) -> i32 = "CompareTo";
            inst fn CompareTo_NativeText2(other: crate::Unity::Collections::NativeText) -> i32 = "CompareTo";
            inst fn CompareTo_NativeText_ReadOnly1(other: crate::Unity::Collections::NativeText_ReadOnly) -> i32 = "CompareTo";
            inst fn ElementAt(index: i32) -> u8 as __il::ByRefMut<u8>;
            inst fn Equals_FixedString128Bytes5(other: crate::Unity::Collections::FixedString128Bytes) -> bool = "Equals";
            inst fn Equals_FixedString32Bytes3(other: crate::Unity::Collections::FixedString32Bytes) -> bool = "Equals";
            inst fn Equals_FixedString4096Bytes7(other: crate::Unity::Collections::FixedString4096Bytes) -> bool = "Equals";
            inst fn Equals_FixedString512Bytes6(other: crate::Unity::Collections::FixedString512Bytes) -> bool = "Equals";
            inst fn Equals_FixedString64Bytes4(other: crate::Unity::Collections::FixedString64Bytes) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject8(other: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Il2CppString0(other: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            inst fn Equals_NativeText2(other: crate::Unity::Collections::NativeText) -> bool = "Equals";
            inst fn Equals_NativeText_ReadOnly1(other: crate::Unity::Collections::NativeText_ReadOnly) -> bool = "Equals";
            inst fn ErrorWrite();
            inst fn GetEnumerator() -> crate::Unity::Collections::NativeText_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetUnsafePtr() -> __il::Gc<__il::Il2CppObject>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn TryResize(newLength: i32, clearOptions: crate::Unity::Collections::NativeArrayOptions) -> bool;
            inst fn _ctor(text: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Capacity() -> i32;
            inst fn get_IsEmpty() -> bool;
            inst fn get_Item(index: i32) -> u8;
            inst fn get_Length() -> i32;
            inst fn get_Value() -> __il::Gc<__il::Il2CppString>;
            static fn op_Equality_ByRef_ByRef0(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef1(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef2(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef3(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>) -> bool = "op_Equality";
            static fn op_Equality_ByRef_ByRef4(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>) -> bool = "op_Equality";
            static fn op_Inequality_ByRef_ByRef0(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString32Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef1(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString64Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef2(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString128Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef3(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString512Bytes>) -> bool = "op_Inequality";
            static fn op_Inequality_ByRef_ByRef4(a: __il::ByRef<crate::Unity::Collections::NativeText_ReadOnly>, b: __il::ByRef<crate::Unity::Collections::FixedString4096Bytes>) -> bool = "op_Inequality";
            inst fn set_Capacity(value: i32);
            inst fn set_IsEmpty(value: bool);
            inst fn set_Item(index: i32, value: u8);
            inst fn set_Length(value: i32);
        }
    }
}
