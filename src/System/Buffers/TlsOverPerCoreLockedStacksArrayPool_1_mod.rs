use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1")]
cordl_type! {
    #[il2cpp("System.Buffers", "TlsOverPerCoreLockedStacksArrayPool`1", feature = "System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1")]
    class TlsOverPerCoreLockedStacksArrayPool_1<T>: crate::System::Buffers::ArrayPool_1<T> {
        fields {
            pub _bucketArraySizes: __il::Gc<__il::Il2CppArray<i32>>,
            pub _buckets: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Buffers::TlsOverPerCoreLockedStacksArrayPool_1_PerCoreLockedStacks<T>>>>,
            pub _callbackCreated: i32,
        }
        types {
            #[cfg(feature = "System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1+LockedStack")]
            pub LockedStack = crate::System::Buffers::TlsOverPerCoreLockedStacksArrayPool_1_LockedStack<T>;
            #[cfg(feature = "System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1+MemoryPressure")]
            pub MemoryPressure = crate::System::Buffers::TlsOverPerCoreLockedStacksArrayPool_1_MemoryPressure<T>;
            #[cfg(feature = "System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1+PerCoreLockedStacks")]
            pub PerCoreLockedStacks = crate::System::Buffers::TlsOverPerCoreLockedStacksArrayPool_1_PerCoreLockedStacks<T>;
        }
        methods {
            inst fn CreatePerCoreLockedStacks(bucketIndex: i32) -> __il::Gc<crate::System::Buffers::TlsOverPerCoreLockedStacksArrayPool_1_PerCoreLockedStacks<T>>;
            static fn Gen2GcCallbackFunc(target: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn GetMemoryPressure() -> crate::System::Buffers::TlsOverPerCoreLockedStacksArrayPool_1_MemoryPressure<T>;
            static fn GetTrimBuffers() -> bool;
            ctor fn New();
            virtual(4) fn Rent(minimumLength: i32) -> __il::Gc<__il::Il2CppArray<T>>;
            virtual(5) fn Return(array: __il::Gc<__il::Il2CppArray<T>>, clearArray: bool);
            inst fn Trim() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_Id() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1+LockedStack")]
cordl_type! {
    #[il2cpp("System.Buffers", "TlsOverPerCoreLockedStacksArrayPool`1/LockedStack", feature = "System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1+LockedStack")]
    class TlsOverPerCoreLockedStacksArrayPool_1_LockedStack<T>: __il::Il2CppObject {
        fields {
            pub _arrays: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppArray<T>>>>,
            pub _count: i32,
            pub _firstStackItemMS: u32,
        }
        methods {
            ctor fn New();
            inst fn Trim(tickCount: u32, id: i32, pressure: crate::System::Buffers::TlsOverPerCoreLockedStacksArrayPool_1_MemoryPressure<T>, bucketSize: i32);
            inst fn TryPop() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn TryPush(array: __il::Gc<__il::Il2CppArray<T>>) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1+MemoryPressure")]
cordl_type! {
    #[il2cpp("System.Buffers", "TlsOverPerCoreLockedStacksArrayPool`1/MemoryPressure")]
    enum TlsOverPerCoreLockedStacksArrayPool_1_MemoryPressure<T>: i32 {
        High = 2i32,
        Low = 0i32,
        Medium = 1i32,
    }
}
#[cfg(
    feature = "cordl_class_System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1+PerCoreLockedStacks"
)]
cordl_type! {
    #[il2cpp("System.Buffers", "TlsOverPerCoreLockedStacksArrayPool`1/PerCoreLockedStacks", feature = "System+Buffers+TlsOverPerCoreLockedStacksArrayPool_1+PerCoreLockedStacks")]
    class TlsOverPerCoreLockedStacksArrayPool_1_PerCoreLockedStacks<T>: __il::Il2CppObject {
        fields {
            pub _perCoreStacks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Buffers::TlsOverPerCoreLockedStacksArrayPool_1_LockedStack<T>>>>,
        }
        methods {
            ctor fn New();
            inst fn Trim(tickCount: u32, id: i32, pressure: crate::System::Buffers::TlsOverPerCoreLockedStacksArrayPool_1_MemoryPressure<T>, bucketSizes: __il::Gc<__il::Il2CppArray<i32>>) -> bool;
            inst fn TryPop() -> __il::Gc<__il::Il2CppArray<T>>;
            inst fn TryPush(array: __il::Gc<__il::Il2CppArray<T>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
