use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Threading+LazyInitializer")]
cordl_type! {
    #[il2cpp("System.Threading", "LazyInitializer", feature = "System+Threading+LazyInitializer")]
    class LazyInitializer: __il::Il2CppObject {
        methods {
            static fn EnsureInitializedCore_ByRefMut0<T>(target: __il::ByRefMut<T>) -> T = "EnsureInitializedCore";
            static fn EnsureInitializedCore_ByRefMut_ByRefMut_Func_1_2<T>(target: __il::ByRefMut<T>, initialized: __il::ByRefMut<bool>, syncLock: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, valueFactory: __il::Gc<crate::System::Func_1<T>>) -> T = "EnsureInitializedCore";
            static fn EnsureInitializedCore_ByRefMut_Func_1_3<T>(target: __il::ByRefMut<T>, syncLock: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, valueFactory: __il::Gc<crate::System::Func_1<T>>) -> T = "EnsureInitializedCore";
            static fn EnsureInitializedCore_Func_1_1<T>(target: __il::ByRefMut<T>, valueFactory: __il::Gc<crate::System::Func_1<T>>) -> T = "EnsureInitializedCore";
            static fn EnsureInitialized_ByRefMut0<T>(target: __il::ByRefMut<T>) -> T = "EnsureInitialized";
            static fn EnsureInitialized_ByRefMut_ByRefMut_Func_1_2<T>(target: __il::ByRefMut<T>, initialized: __il::ByRefMut<bool>, syncLock: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, valueFactory: __il::Gc<crate::System::Func_1<T>>) -> T = "EnsureInitialized";
            static fn EnsureInitialized_ByRefMut_Func_1_3<T>(target: __il::ByRefMut<T>, syncLock: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>, valueFactory: __il::Gc<crate::System::Func_1<T>>) -> T = "EnsureInitialized";
            static fn EnsureInitialized_Func_1_1<T>(target: __il::ByRefMut<T>, valueFactory: __il::Gc<crate::System::Func_1<T>>) -> T = "EnsureInitialized";
            static fn EnsureLockInitialized(syncLock: __il::ByRefMut<__il::Gc<__il::Il2CppObject>>) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
