use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeAppendBuffer")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeAppendBuffer", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeAppendBuffer")]
    struct UnsafeAppendBuffer {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Length: i32,
            pub Capacity: i32,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub Alignment: i32,
        }
        types {
            #[cfg(feature = "Unity+Collections+LowLevel+Unsafe+UnsafeAppendBuffer+Reader")]
            pub Reader = crate::Unity::Collections::LowLevel::Unsafe::UnsafeAppendBuffer_Reader;
        }
        methods {
            inst fn AddArray<T>(ptr: __il::Gc<__il::Il2CppObject>, length: i32);
            inst fn Add_Il2CppObject_i32_1(ptr: __il::Gc<__il::Il2CppObject>, structSize: i32) = "Add";
            inst fn Add_NativeArray_1_2<T>(value: crate::Unity::Collections::NativeArray_1<T>) = "Add";
            inst fn Add_T0<T>(value: T) = "Add";
            inst fn AsReader() -> crate::Unity::Collections::LowLevel::Unsafe::UnsafeAppendBuffer_Reader;
            static fn CheckAlignment(alignment: i32);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            inst fn Pop_0<T>() -> T = "Pop";
            inst fn Pop_Il2CppObject_i32_1(ptr: __il::Gc<__il::Il2CppObject>, structSize: i32) = "Pop";
            inst fn Reset();
            inst fn ResizeUninitialized(length: i32);
            inst fn SetCapacity(capacity: i32);
            inst fn _ctor_Il2CppObject1(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn _ctor_i32_AllocatorManager_AllocatorHandle0(initialCapacity: i32, alignment: i32, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_IsEmpty() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+LowLevel+Unsafe+UnsafeAppendBuffer+Reader")]
cordl_type! {
    #[il2cpp("Unity.Collections.LowLevel.Unsafe", "UnsafeAppendBuffer/Reader", feature = "Unity+Collections+LowLevel+Unsafe+UnsafeAppendBuffer+Reader")]
    struct UnsafeAppendBuffer_Reader {
        fields {
            pub Ptr: __il::Gc<__il::Il2CppObject>,
            pub Size: i32,
            pub Offset: i32,
        }
        methods {
            inst fn CheckBounds(structSize: i32);
            inst fn ReadNextArray<T>(length: __il::ByRefMut<i32>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ReadNext_1<T>() -> T = "ReadNext";
            inst fn ReadNext_ByRefMut0<T>(value: __il::ByRefMut<T>) = "ReadNext";
            inst fn ReadNext_ByRefMut_AllocatorManager_AllocatorHandle3<T>(value: __il::ByRefMut<crate::Unity::Collections::NativeArray_1<T>>, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = "ReadNext";
            inst fn ReadNext_i32_2(structSize: i32) -> __il::Gc<__il::Il2CppObject> = "ReadNext";
            inst fn _ctor_ByRefMut0(buffer: __il::ByRefMut<crate::Unity::Collections::LowLevel::Unsafe::UnsafeAppendBuffer>) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_1(ptr: __il::Gc<__il::Il2CppObject>, length: i32) = ".ctor";
            inst fn get_EndOfBuffer() -> bool;
        }
    }
}
