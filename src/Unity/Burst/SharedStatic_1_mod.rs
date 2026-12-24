use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+SharedStatic_1")]
cordl_type! {
    #[il2cpp("Unity.Burst", "SharedStatic`1", feature = "Unity+Burst+SharedStatic_1")]
    struct SharedStatic_1<T> {
        fields {
            pub _buffer: __il::Gc<__il::Il2CppObject>,
        }
        consts {
            DefaultAlignment: u32 = 16u32;
        }
        methods {
            static fn CheckIf_T_IsUnmanagedOrThrow();
            static fn GetOrCreatePartiallyUnsafeWithHashCode<TSubContext>(alignment: u32, hashCode: i64) -> crate::Unity::Burst::SharedStatic_1<T>;
            static fn GetOrCreatePartiallyUnsafeWithSubHashCode<TContext>(alignment: u32, subHashCode: i64) -> crate::Unity::Burst::SharedStatic_1<T>;
            static fn GetOrCreateUnsafe(alignment: u32, hashCode: i64, subHashCode: i64) -> crate::Unity::Burst::SharedStatic_1<T>;
            static fn GetOrCreate_Type_Type_u32_3(contextType: __il::Gc<crate::System::Type>, subContextType: __il::Gc<crate::System::Type>, alignment: u32) -> crate::Unity::Burst::SharedStatic_1<T> = "GetOrCreate";
            static fn GetOrCreate_Type_u32_2(contextType: __il::Gc<crate::System::Type>, alignment: u32) -> crate::Unity::Burst::SharedStatic_1<T> = "GetOrCreate";
            static fn GetOrCreate_u32_0<TContext>(alignment: u32) -> crate::Unity::Burst::SharedStatic_1<T> = "GetOrCreate";
            static fn GetOrCreate_u32_1<TContext, TSubContext>(alignment: u32) -> crate::Unity::Burst::SharedStatic_1<T> = "GetOrCreate";
            inst fn _ctor(buffer: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_Data() -> T as __il::ByRefMut<T>;
            inst fn get_UnsafeDataPointer() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
