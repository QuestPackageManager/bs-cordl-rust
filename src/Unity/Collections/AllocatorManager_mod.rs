use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager", feature = "Unity+Collections+AllocatorManager")]
    class AllocatorManager: __il::Il2CppObject {
        consts {
            FirstUserIndex: u16 = 64u16;
            MaxNumCustomAllocators: u16 = 32768u16;
            kErrorBufferOverflow: i32 = -1i32;
            kErrorNone: i32 = 0i32;
        }
        types {
            #[cfg(feature = "Unity+Collections+AllocatorManager+AllocatorCache_1")]
            pub AllocatorCache_1<T> = crate::Unity::Collections::AllocatorManager_AllocatorCache_1<T>;
            #[cfg(feature = "Unity+Collections+AllocatorManager+AllocatorHandle")]
            pub AllocatorHandle = crate::Unity::Collections::AllocatorManager_AllocatorHandle;
            #[cfg(feature = "Unity+Collections+AllocatorManager+Array16_1")]
            pub Array16_1<T> = crate::Unity::Collections::AllocatorManager_Array16_1<T>;
            #[cfg(feature = "Unity+Collections+AllocatorManager+Array256_1")]
            pub Array256_1<T> = crate::Unity::Collections::AllocatorManager_Array256_1<T>;
            #[cfg(feature = "Unity+Collections+AllocatorManager+Array32768_1")]
            pub Array32768_1<T> = crate::Unity::Collections::AllocatorManager_Array32768_1<T>;
            #[cfg(feature = "Unity+Collections+AllocatorManager+Array4096_1")]
            pub Array4096_1<T> = crate::Unity::Collections::AllocatorManager_Array4096_1<T>;
            #[cfg(feature = "Unity+Collections+AllocatorManager+Block")]
            pub Block = crate::Unity::Collections::AllocatorManager_Block;
            #[cfg(feature = "Unity+Collections+AllocatorManager+BlockHandle")]
            pub BlockHandle = crate::Unity::Collections::AllocatorManager_BlockHandle;
            #[cfg(feature = "Unity+Collections+AllocatorManager+IAllocator")]
            IAllocator = crate::Unity::Collections::AllocatorManager_IAllocator;
            #[cfg(feature = "Unity+Collections+AllocatorManager+Managed")]
            pub Managed = crate::Unity::Collections::AllocatorManager_Managed;
            #[cfg(feature = "Unity+Collections+AllocatorManager+Range")]
            pub Range = crate::Unity::Collections::AllocatorManager_Range;
            #[cfg(feature = "Unity+Collections+AllocatorManager+SharedStatics")]
            pub SharedStatics = crate::Unity::Collections::AllocatorManager_SharedStatics;
            #[cfg(feature = "Unity+Collections+AllocatorManager+SlabAllocator")]
            pub SlabAllocator = crate::Unity::Collections::AllocatorManager_SlabAllocator;
            #[cfg(feature = "Unity+Collections+AllocatorManager+StackAllocator")]
            pub StackAllocator = crate::Unity::Collections::AllocatorManager_StackAllocator;
            #[cfg(feature = "Unity+Collections+AllocatorManager+TableEntry")]
            pub TableEntry = crate::Unity::Collections::AllocatorManager_TableEntry;
            #[cfg(feature = "Unity+Collections+AllocatorManager+TryFunction")]
            pub TryFunction = crate::Unity::Collections::AllocatorManager_TryFunction;
        }
        methods {
            static fn AllocateBlock_U1<T, U>(t: __il::ByRefMut<T>, u: U, items: i32) -> crate::Unity::Collections::AllocatorManager_Block = "AllocateBlock";
            static fn AllocateBlock_i32_i32_0<T>(t: __il::ByRefMut<T>, sizeOf: i32, alignOf: i32, items: i32) -> crate::Unity::Collections::AllocatorManager_Block = "AllocateBlock";
            static fn AllocateStruct<T, U>(t: __il::ByRefMut<T>, u: U, items: i32) -> __il::Gc<__il::Il2CppObject>;
            static fn Allocate_AllocatorManager_AllocatorHandle_i32_3<T>(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle, items: i32) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            static fn Allocate_AllocatorManager_AllocatorHandle_i32_i32_i32_2(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle, itemSizeInBytes: i32, alignmentInBytes: i32, items: i32) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            static fn Allocate_ByRefMut_U_i32_1<T, U>(t: __il::ByRefMut<T>, u: U, items: i32) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            static fn Allocate_ByRefMut_i32_i32_i32_0<T>(t: __il::ByRefMut<T>, sizeOf: i32, alignOf: i32, items: i32) -> __il::Gc<__il::Il2CppObject> = "Allocate";
            static fn CheckDelegate(useDelegate: __il::ByRefMut<bool>);
            static fn CheckFailedToAllocate(error: i32);
            static fn CheckFailedToFree(error: i32);
            static fn CheckValid(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            static fn ConvertToAllocatorHandle(a: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::AllocatorManager_AllocatorHandle;
            static fn CreateAllocator<T>(backingAllocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle, isGlobal: bool, globalIndex: i32) -> T as __il::ByRefMut<T>;
            static fn DestroyAllocator<T>(t: __il::ByRefMut<T>, backingAllocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            static fn FreeBlock<T>(t: __il::ByRefMut<T>, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>);
            static fn Free_AllocatorManager_AllocatorHandle3(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle, pointer: __il::Gc<__il::Il2CppObject>) = "Free";
            static fn Free_AllocatorManager_AllocatorHandle_i32_4<T>(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle, pointer: __il::Gc<__il::Il2CppObject>, items: i32) = "Free";
            static fn Free_AllocatorManager_AllocatorHandle_i32_i32_i32_2(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle, pointer: __il::Gc<__il::Il2CppObject>, itemSizeInBytes: i32, alignmentInBytes: i32, items: i32) = "Free";
            static fn Free_ByRefMut_i32_1<T, U>(t: __il::ByRefMut<T>, pointer: __il::Gc<__il::Il2CppObject>, items: i32) = "Free";
            static fn Free_ByRefMut_i32_i32_i32_0<T>(t: __il::ByRefMut<T>, pointer: __il::Gc<__il::Il2CppObject>, sizeOf: i32, alignOf: i32, items: i32) = "Free";
            static fn Initialize();
            static fn Install_AllocatorManager_TryFunction1(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle, allocatorState: crate::System::IntPtr, function: __il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>) = "Install";
            static fn Install_FunctionPointer_1_AllocatorManager_TryFunction__cordl_bool0(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle, allocatorState: crate::System::IntPtr, functionPointer: crate::Unity::Burst::FunctionPointer_1<__il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>>, function: __il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>, IsAutoDispose: bool) = "Install";
            static fn IsCustomAllocator(allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            static fn LegacyOf(handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> crate::Unity::Collections::Allocator;
            static fn Register_ByRefMut__cordl_bool_i32_1<T>(t: __il::ByRefMut<T>, IsAutoDispose: bool, isGlobal: bool, globalIndex: i32) = "Register";
            static fn Register_IntPtr_FunctionPointer_1__cordl_bool_i32_0(allocatorState: crate::System::IntPtr, functionPointer: crate::Unity::Burst::FunctionPointer_1<__il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>>, IsAutoDispose: bool, isGlobal: bool, globalIndex: i32) -> crate::Unity::Collections::AllocatorManager_AllocatorHandle = "Register";
            static fn Shutdown();
            static fn Try(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            static fn TryLegacy(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            static fn UnmanagedUnregister<T>(t: __il::ByRefMut<T>);
            static fn Unregister<T>(t: __il::ByRefMut<T>);
            static fn UseDelegate() -> bool;
            static fn allocate_block(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            static fn forward_mono_allocate_block(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>, error: __il::ByRefMut<i32>);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+AllocatorCache_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/AllocatorCache`1", feature = "Unity+Collections+AllocatorManager+AllocatorCache_1")]
    class AllocatorManager_AllocatorCache_1<T>: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+AllocatorHandle")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/AllocatorHandle", feature = "Unity+Collections+AllocatorManager+AllocatorHandle")]
    struct AllocatorManager_AllocatorHandle {
        implements {
            crate::System::IComparable_1<crate::Unity::Collections::AllocatorManager_AllocatorHandle>,
            crate::System::IDisposable,
            crate::System::IEquatable_1<crate::Unity::Collections::AllocatorManager_AllocatorHandle>,
            crate::Unity::Collections::AllocatorManager_IAllocator,
        }
        fields {
            pub Index: u16,
            pub Version: u16,
        }
        methods {
            inst fn AllocateBlock<T>(items: i32) -> crate::Unity::Collections::AllocatorManager_Block;
            static fn CheckAllocatedSuccessfully(error: i32);
            inst fn CompareTo(other: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> i32;
            inst fn Dispose();
            inst fn Equals_Allocator2(other: crate::Unity::Collections::Allocator) -> bool = "Equals";
            inst fn Equals_AllocatorManager_AllocatorHandle1(other: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool = "Equals";
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IncrementVersion();
            inst fn Install(tableEntry: crate::Unity::Collections::AllocatorManager_TableEntry);
            inst fn Rewind();
            inst fn Try(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            inst fn TryAllocateBlock<T>(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>, items: i32) -> i32;
            inst fn get_Function() -> __il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>;
            inst fn get_Handle() -> crate::Unity::Collections::AllocatorManager_AllocatorHandle;
            inst fn get_IsAutoDispose() -> bool;
            inst fn get_IsCustomAllocator() -> bool;
            inst fn get_IsInstalled() -> bool;
            inst fn get_TableEntry() -> crate::Unity::Collections::AllocatorManager_TableEntry as __il::ByRefMut<crate::Unity::Collections::AllocatorManager_TableEntry>;
            inst fn get_ToAllocator() -> crate::Unity::Collections::Allocator;
            inst fn get_Value() -> i32;
            static fn op_Equality(lhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle, rhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            static fn op_GreaterThan(lhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle, rhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            static fn op_GreaterThanOrEqual(lhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle, rhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            static fn op_Implicit(a: crate::Unity::Collections::Allocator) -> crate::Unity::Collections::AllocatorManager_AllocatorHandle;
            static fn op_Inequality(lhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle, rhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            static fn op_LessThan(lhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle, rhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            static fn op_LessThanOrEqual(lhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle, rhs: crate::Unity::Collections::AllocatorManager_AllocatorHandle) -> bool;
            inst fn set_Handle(value: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+Array16_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/Array16`1", feature = "Unity+Collections+AllocatorManager+Array16_1")]
    struct AllocatorManager_Array16_1<T> {
        fields {
            pub f0: T,
            pub f1: T,
            pub f2: T,
            pub f3: T,
            pub f4: T,
            pub f5: T,
            pub f6: T,
            pub f7: T,
            pub f8: T,
            pub f9: T,
            pub f10: T,
            pub f11: T,
            pub f12: T,
            pub f13: T,
            pub f14: T,
            pub f15: T,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+Array256_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/Array256`1", feature = "Unity+Collections+AllocatorManager+Array256_1")]
    struct AllocatorManager_Array256_1<T> {
        fields {
            pub f0: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f1: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f2: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f3: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f4: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f5: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f6: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f7: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f8: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f9: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f10: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f11: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f12: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f13: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f14: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
            pub f15: crate::Unity::Collections::AllocatorManager_Array16_1<T>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+Array32768_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/Array32768`1", feature = "Unity+Collections+AllocatorManager+Array32768_1")]
    struct AllocatorManager_Array32768_1<T> {
        implements {
            crate::Unity::Collections::IIndexable_1<T>,
        }
        fields {
            pub f0: crate::Unity::Collections::AllocatorManager_Array4096_1<T>,
            pub f1: crate::Unity::Collections::AllocatorManager_Array4096_1<T>,
            pub f2: crate::Unity::Collections::AllocatorManager_Array4096_1<T>,
            pub f3: crate::Unity::Collections::AllocatorManager_Array4096_1<T>,
            pub f4: crate::Unity::Collections::AllocatorManager_Array4096_1<T>,
            pub f5: crate::Unity::Collections::AllocatorManager_Array4096_1<T>,
            pub f6: crate::Unity::Collections::AllocatorManager_Array4096_1<T>,
            pub f7: crate::Unity::Collections::AllocatorManager_Array4096_1<T>,
        }
        methods {
            inst fn ElementAt(index: i32) -> T as __il::ByRefMut<T>;
            inst fn get_Length() -> i32;
            inst fn set_Length(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+Array4096_1")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/Array4096`1", feature = "Unity+Collections+AllocatorManager+Array4096_1")]
    struct AllocatorManager_Array4096_1<T> {
        fields {
            pub f0: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f1: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f2: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f3: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f4: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f5: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f6: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f7: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f8: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f9: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f10: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f11: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f12: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f13: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f14: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
            pub f15: crate::Unity::Collections::AllocatorManager_Array256_1<T>,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+Block")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/Block", feature = "Unity+Collections+AllocatorManager+Block")]
    struct AllocatorManager_Block {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub Range: crate::Unity::Collections::AllocatorManager_Range,
            pub BytesPerItem: i32,
            pub AllocatedItems: i32,
            pub Log2Alignment: u8,
            pub Padding0: u8,
            pub Padding1: u16,
            pub Padding2: u32,
        }
        methods {
            inst fn Allocate();
            inst fn CheckFailedToAllocate(error: i32);
            inst fn CheckFailedToFree(error: i32);
            inst fn Dispose();
            inst fn Free();
            inst fn TryAllocate() -> i32;
            inst fn TryFree() -> i32;
            inst fn get_Alignment() -> i32;
            inst fn get_AllocatedBytes() -> i64;
            inst fn get_Bytes() -> i64;
            inst fn set_Alignment(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+BlockHandle")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/BlockHandle", feature = "Unity+Collections+AllocatorManager+BlockHandle")]
    struct AllocatorManager_BlockHandle {
        fields {
            pub Value: u16,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+IAllocator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/IAllocator", feature = "Unity+Collections+AllocatorManager+IAllocator")]
    interface AllocatorManager_IAllocator, contract = AllocatorManager_IAllocator_Methods {
        implements {
            crate::System::IDisposable,
        }
        methods {
            virtual(1) fn Try(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            virtual(0) fn get_Function() -> __il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>;
            virtual(2) fn get_Handle() -> crate::Unity::Collections::AllocatorManager_AllocatorHandle;
            virtual(6) fn get_IsAutoDispose() -> bool;
            virtual(5) fn get_IsCustomAllocator() -> bool;
            virtual(4) fn get_ToAllocator() -> crate::Unity::Collections::Allocator;
            virtual(3) fn set_Handle(value: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+Managed")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/Managed", feature = "Unity+Collections+AllocatorManager+Managed")]
    class AllocatorManager_Managed: __il::Il2CppObject {
        methods {
            static fn RegisterDelegate(index: i32, function: __il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>);
            static fn UnregisterDelegate(index: i32);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+Range")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/Range", feature = "Unity+Collections+AllocatorManager+Range")]
    struct AllocatorManager_Range {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub Pointer: crate::System::IntPtr,
            pub Items: i32,
            pub Allocator: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        methods {
            inst fn Dispose();
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+SharedStatics")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/SharedStatics", feature = "Unity+Collections+AllocatorManager+SharedStatics")]
    class AllocatorManager_SharedStatics: __il::Il2CppObject {
        types {
            #[cfg(feature = "Unity+Collections+AllocatorManager+SharedStatics+IsAutoDispose")]
            pub IsAutoDispose = crate::Unity::Collections::AllocatorManager_SharedStatics_IsAutoDispose;
            #[cfg(feature = "Unity+Collections+AllocatorManager+SharedStatics+IsInstalled")]
            pub IsInstalled = crate::Unity::Collections::AllocatorManager_SharedStatics_IsInstalled;
            #[cfg(feature = "Unity+Collections+AllocatorManager+SharedStatics+TableEntry")]
            pub TableEntry = crate::Unity::Collections::AllocatorManager_SharedStatics_TableEntry;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+SharedStatics+IsAutoDispose")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/SharedStatics/IsAutoDispose", feature = "Unity+Collections+AllocatorManager+SharedStatics+IsAutoDispose")]
    class AllocatorManager_SharedStatics_IsAutoDispose: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+SharedStatics+IsInstalled")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/SharedStatics/IsInstalled", feature = "Unity+Collections+AllocatorManager+SharedStatics+IsInstalled")]
    class AllocatorManager_SharedStatics_IsInstalled: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+SharedStatics+TableEntry")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/SharedStatics/TableEntry", feature = "Unity+Collections+AllocatorManager+SharedStatics+TableEntry")]
    class AllocatorManager_SharedStatics_TableEntry: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+SlabAllocator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/SlabAllocator", feature = "Unity+Collections+AllocatorManager+SlabAllocator")]
    struct AllocatorManager_SlabAllocator {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::AllocatorManager_IAllocator,
        }
        fields {
            pub m_handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub Storage: crate::Unity::Collections::AllocatorManager_Block,
            pub Log2SlabSizeInBytes: i32,
            pub Occupied: crate::Unity::Collections::FixedList4096Bytes_1<i32>,
            pub budgetInBytes: i64,
            pub allocatedBytes: i64,
        }
        types {
            #[cfg(feature = "Unity+Collections+AllocatorManager+SlabAllocator+Try_000000B9_BurstDirectCall")]
            pub Try_000000B9_BurstDirectCall = crate::Unity::Collections::AllocatorManager_SlabAllocator_Try_000000B9_BurstDirectCall;
            #[cfg(feature = "Unity+Collections+AllocatorManager+SlabAllocator+Try_000000B9_PostfixBurstDelegate")]
            pub Try_000000B9_PostfixBurstDelegate = crate::Unity::Collections::AllocatorManager_SlabAllocator_Try_000000B9_PostfixBurstDelegate;
        }
        methods {
            inst fn Dispose();
            inst fn Initialize(storage: crate::Unity::Collections::AllocatorManager_Block, slabSizeInBytes: i32, budget: i64);
            static fn Try_BurstManaged(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try$BurstManaged";
            inst fn Try_ByRefMut0(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try";
            static fn Try_IntPtr_ByRefMut1(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try";
            inst fn get_AllocatedBytes() -> i64;
            inst fn get_BudgetInBytes() -> i64;
            inst fn get_Function() -> __il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>;
            inst fn get_Handle() -> crate::Unity::Collections::AllocatorManager_AllocatorHandle;
            inst fn get_IsCustomAllocator() -> bool;
            inst fn get_SlabSizeInBytes() -> i32;
            inst fn get_Slabs() -> i32;
            inst fn get_ToAllocator() -> crate::Unity::Collections::Allocator;
            inst fn set_Handle(value: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            inst fn set_SlabSizeInBytes(value: i32);
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+AllocatorManager+SlabAllocator+Try_000000B9_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/SlabAllocator/Try_000000B9$BurstDirectCall", feature = "Unity+Collections+AllocatorManager+SlabAllocator+Try_000000B9_BurstDirectCall")]
    class AllocatorManager_SlabAllocator_Try_000000B9_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+AllocatorManager+SlabAllocator+Try_000000B9_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/SlabAllocator/Try_000000B9$PostfixBurstDelegate", feature = "Unity+Collections+AllocatorManager+SlabAllocator+Try_000000B9_PostfixBurstDelegate")]
    class AllocatorManager_SlabAllocator_Try_000000B9_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>, arg2: __il::Gc<crate::System::AsyncCallback>, arg3: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+StackAllocator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/StackAllocator", feature = "Unity+Collections+AllocatorManager+StackAllocator")]
    struct AllocatorManager_StackAllocator {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::AllocatorManager_IAllocator,
        }
        fields {
            pub m_handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub m_storage: crate::Unity::Collections::AllocatorManager_Block,
            pub m_top: i64,
        }
        types {
            #[cfg(feature = "Unity+Collections+AllocatorManager+StackAllocator+Try_000000AB_BurstDirectCall")]
            pub Try_000000AB_BurstDirectCall = crate::Unity::Collections::AllocatorManager_StackAllocator_Try_000000AB_BurstDirectCall;
            #[cfg(feature = "Unity+Collections+AllocatorManager+StackAllocator+Try_000000AB_PostfixBurstDelegate")]
            pub Try_000000AB_PostfixBurstDelegate = crate::Unity::Collections::AllocatorManager_StackAllocator_Try_000000AB_PostfixBurstDelegate;
        }
        methods {
            inst fn Dispose();
            inst fn Initialize(storage: crate::Unity::Collections::AllocatorManager_Block);
            static fn Try_BurstManaged(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try$BurstManaged";
            inst fn Try_ByRefMut0(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try";
            static fn Try_IntPtr_ByRefMut1(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try";
            inst fn get_Function() -> __il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>;
            inst fn get_Handle() -> crate::Unity::Collections::AllocatorManager_AllocatorHandle;
            inst fn get_IsCustomAllocator() -> bool;
            inst fn get_ToAllocator() -> crate::Unity::Collections::Allocator;
            inst fn set_Handle(value: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+AllocatorManager+StackAllocator+Try_000000AB_BurstDirectCall"
)]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/StackAllocator/Try_000000AB$BurstDirectCall", feature = "Unity+Collections+AllocatorManager+StackAllocator+Try_000000AB_BurstDirectCall")]
    class AllocatorManager_StackAllocator_Try_000000AB_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+AllocatorManager+StackAllocator+Try_000000AB_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/StackAllocator/Try_000000AB$PostfixBurstDelegate", feature = "Unity+Collections+AllocatorManager+StackAllocator+Try_000000AB_PostfixBurstDelegate")]
    class AllocatorManager_StackAllocator_Try_000000AB_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>, arg2: __il::Gc<crate::System::AsyncCallback>, arg3: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+TableEntry")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/TableEntry", feature = "Unity+Collections+AllocatorManager+TableEntry")]
    struct AllocatorManager_TableEntry {
        fields {
            pub function: crate::System::IntPtr,
            pub state: crate::System::IntPtr,
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AllocatorManager+TryFunction")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AllocatorManager/TryFunction", feature = "Unity+Collections+AllocatorManager+TryFunction")]
    class AllocatorManager_TryFunction: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>, result: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(allocatorState: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
