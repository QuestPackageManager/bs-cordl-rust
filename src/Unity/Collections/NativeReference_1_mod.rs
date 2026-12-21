use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+NativeReference_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeReference`1", feature = "Unity+Collections+NativeReference_1")]
    struct NativeReference_1<T> {
        implements {
            crate::System::IDisposable,
            crate::System::IEquatable_1<crate::Unity::Collections::NativeReference_1<T>>,
            crate::Unity::Collections::INativeDisposable,
        }
        fields {
            pub m_Data: __il::Gc<__il::Il2CppObject>,
            pub m_AllocatorLabel: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        types {
            #[cfg(feature = "Unity+Collections+NativeReference_1+ReadOnly")]
            pub ReadOnly = crate::Unity::Collections::NativeReference_1_ReadOnly<T>;
        }
        methods {
            static fn Allocate(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, reference: __il::ByRefMut<crate::Unity::Collections::NativeReference_1<T>>);
            inst fn AsReadOnly() -> crate::Unity::Collections::NativeReference_1_ReadOnly<T>;
            static fn Copy(dst: crate::Unity::Collections::NativeReference_1<T>, src: crate::Unity::Collections::NativeReference_1<T>);
            inst fn CopyFrom(reference: crate::Unity::Collections::NativeReference_1<T>);
            inst fn CopyTo(reference: crate::Unity::Collections::NativeReference_1<T>);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) -> crate::Unity::Jobs::JobHandle = "Dispose";
            virtual(0) fn Equals_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_NativeReference_1_0(other: crate::Unity::Collections::NativeReference_1<T>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_AllocatorManager_AllocatorHandle_NativeArrayOptions0(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn _ctor_T_AllocatorManager_AllocatorHandle1(value: T, allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_Value() -> T;
            static fn op_Equality(left: crate::Unity::Collections::NativeReference_1<T>, right: crate::Unity::Collections::NativeReference_1<T>) -> bool;
            static fn op_Implicit(nativeReference: crate::Unity::Collections::NativeReference_1<T>) -> crate::Unity::Collections::NativeReference_1_ReadOnly<T>;
            static fn op_Inequality(left: crate::Unity::Collections::NativeReference_1<T>, right: crate::Unity::Collections::NativeReference_1<T>) -> bool;
            inst fn set_Value(value: T);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+NativeReference_1+ReadOnly")]
cordl_type! {
    #[il2cpp("Unity.Collections", "NativeReference`1/ReadOnly", feature = "Unity+Collections+NativeReference_1+ReadOnly")]
    struct NativeReference_1_ReadOnly<T> {
        fields {
            pub m_Data: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn _ctor(data: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Value() -> T;
        }
    }
}
