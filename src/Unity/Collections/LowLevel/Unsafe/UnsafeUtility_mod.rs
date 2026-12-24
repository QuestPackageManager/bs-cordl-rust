use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeUtility")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeUtility", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeUtility")]
    class UnsafeUtility: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeUtility+AlignOfHelper_1")]
            pub AlignOfHelper_1<T> = crate::Unity::Collections::LowLevel::Unsafe::UnsafeUtility_AlignOfHelper_1<T>;
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeUtility+TypeFlagsCache_1")]
            pub TypeFlagsCache_1<T> = crate::Unity::Collections::LowLevel::Unsafe::UnsafeUtility_TypeFlagsCache_1<T>;
        }
        methods {
            static fn AddressOf<T>(output: __il::ByRefMut<T>) -> __il::Gc<__il::Il2CppObject>;
            static fn AlignOf<T>() -> i32;
            static fn ArrayElementAsRef<T>(ptr: __il::Gc<__il::Il2CppObject>, index: i32) -> T as __il::ByRefMut<T>;
            static fn AsRef<T>(ptr: __il::Gc<__il::Il2CppObject>) -> T as __il::ByRefMut<T>;
            static fn As_ByRefMut0<U, T>(from: __il::ByRefMut<U>) -> T as __il::ByRefMut<T> = "As";
            static fn As_Il2CppObject1<T>(from: __il::Gc<__il::Il2CppObject>) -> T = "As";
            static fn CopyPtrToStructure<T>(ptr: __il::Gc<__il::Il2CppObject>, output: __il::ByRefMut<T>);
            static fn CopyStructureToPtr<T>(input: __il::ByRefMut<T>, ptr: __il::Gc<__il::Il2CppObject>);
            static fn EnumEquals<T>(lhs: T, rhs: T) -> bool;
            static fn EnumToInt<T>(enumValue: T) -> i32;
            static fn FreeTracked(memory: __il::Gc<__il::Il2CppObject>, allocator: crate::Unity::Collections::Allocator);
            static fn Free_Allocator0(memory: __il::Gc<__il::Il2CppObject>, allocator: crate::Unity::Collections::Allocator) = "Free";
            static fn Free_MemoryLabel1(memory: __il::Gc<__il::Il2CppObject>, label: crate::Unity::Collections::MemoryLabel) = "Free";
            static fn GetReasonForArrayNonBlittable(arr: __il::Gc<crate::System::Array>) -> __il::Gc<__il::Il2CppString>;
            static fn GetReasonForGenericListNonBlittable<T>() -> __il::Gc<__il::Il2CppString>;
            static fn GetReasonForTypeNonBlittableImpl(t: __il::Gc<crate::System::Type>, name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetScriptingTypeFlags(_cordl_type: __il::Gc<crate::System::Type>) -> i32;
            static fn InternalCopyPtrToStructure<T>(ptr: __il::Gc<__il::Il2CppObject>, output: __il::ByRefMut<T>);
            static fn InternalCopyStructureToPtr<T>(input: __il::ByRefMut<T>, ptr: __il::Gc<__il::Il2CppObject>);
            static fn InternalEnumToInt<T>(enumValue: __il::ByRefMut<T>, intValue: __il::ByRefMut<i32>);
            static fn IsArrayBlittable(arr: __il::Gc<crate::System::Array>) -> bool;
            static fn IsBlittableValueType(t: __il::Gc<crate::System::Type>) -> bool;
            static fn IsBlittable_0<T>() -> bool = "IsBlittable";
            static fn IsBlittable_Type1(_cordl_type: __il::Gc<crate::System::Type>) -> bool = "IsBlittable";
            static fn IsGenericListBlittable<T>() -> bool;
            static fn IsUnmanaged<T>() -> bool;
            static fn LeakErase(handle: crate::System::IntPtr, category: crate::Unity::Collections::LeakCategory) -> i32;
            static fn LeakRecord(handle: crate::System::IntPtr, category: crate::Unity::Collections::LeakCategory, callstacksToSkip: i32) -> i32;
            static fn MallocTracked_IntPtr1(_cordl_size: i64, alignment: i32, allocator: crate::Unity::Collections::Allocator, callstacksToSkip: i32, label: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject> = "MallocTracked";
            static fn MallocTracked_i64_i32_Allocator_i32_0(_cordl_size: i64, alignment: i32, allocator: crate::Unity::Collections::Allocator, callstacksToSkip: i32) -> __il::Gc<__il::Il2CppObject> = "MallocTracked";
            static fn Malloc_Allocator0(_cordl_size: i64, alignment: i32, allocator: crate::Unity::Collections::Allocator) -> __il::Gc<__il::Il2CppObject> = "Malloc";
            static fn Malloc_Allocator_IntPtr2(_cordl_size: i64, alignment: i32, allocator: crate::Unity::Collections::Allocator, label: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject> = "Malloc";
            static fn Malloc_MemoryLabel1(_cordl_size: i64, alignment: i32, label: crate::Unity::Collections::MemoryLabel) -> __il::Gc<__il::Il2CppObject> = "Malloc";
            static fn MemClear(destination: __il::Gc<__il::Il2CppObject>, _cordl_size: i64);
            static fn MemCmp(ptr1: __il::Gc<__il::Il2CppObject>, ptr2: __il::Gc<__il::Il2CppObject>, _cordl_size: i64) -> i32;
            static fn MemCpy(destination: __il::Gc<__il::Il2CppObject>, source: __il::Gc<__il::Il2CppObject>, _cordl_size: i64);
            static fn MemCpyReplicate(destination: __il::Gc<__il::Il2CppObject>, source: __il::Gc<__il::Il2CppObject>, _cordl_size: i32, count: i32);
            static fn MemCpyStride(destination: __il::Gc<__il::Il2CppObject>, destinationStride: i32, source: __il::Gc<__il::Il2CppObject>, sourceStride: i32, elementSize: i32, count: i32);
            static fn MemMove(destination: __il::Gc<__il::Il2CppObject>, source: __il::Gc<__il::Il2CppObject>, _cordl_size: i64);
            static fn MemSet(destination: __il::Gc<__il::Il2CppObject>, value: u8, _cordl_size: i64);
            static fn ReadArrayElement<T>(source: __il::Gc<__il::Il2CppObject>, index: i32) -> T;
            static fn ReadArrayElementWithStride<T>(source: __il::Gc<__il::Il2CppObject>, index: i32, stride: i32) -> T;
            static fn SizeOf_1<T>() -> i32 = "SizeOf";
            static fn SizeOf_Type0(_cordl_type: __il::Gc<crate::System::Type>) -> i32 = "SizeOf";
            static fn WriteArrayElement<T>(destination: __il::Gc<__il::Il2CppObject>, index: i32, value: T);
            static fn WriteArrayElementWithStride<T>(destination: __il::Gc<__il::Il2CppObject>, index: i32, stride: i32, value: T);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeUtility+AlignOfHelper_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeUtility/AlignOfHelper`1", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeUtility+AlignOfHelper_1")]
    struct UnsafeUtility_AlignOfHelper_1<T> {
        fields {
            pub dummy: u8,
            pub data: T,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeUtility+TypeFlagsCache_1")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeUtility/TypeFlagsCache`1", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeUtility+TypeFlagsCache_1")]
    struct UnsafeUtility_TypeFlagsCache_1<T>, default = zeroed {
        fields {
            __cordl_padding: crate::__cordl::Padding<1, u8>,
        }
        methods {
            static fn Init(flags: __il::ByRefMut<i32>);
        }
    }
}
