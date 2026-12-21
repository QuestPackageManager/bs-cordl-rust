use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Collections+AutoFreeAllocator")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AutoFreeAllocator", feature = "Unity+Collections+AutoFreeAllocator")]
    struct AutoFreeAllocator {
        implements {
            crate::System::IDisposable,
            crate::Unity::Collections::AllocatorManager_IAllocator,
        }
        fields {
            pub m_allocated: crate::Unity::Collections::ArrayOfArrays_1<crate::System::IntPtr>,
            pub m_tofree: crate::Unity::Collections::ArrayOfArrays_1<crate::System::IntPtr>,
            pub m_handle: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
            pub m_backingAllocatorHandle: crate::Unity::Collections::AllocatorManager_AllocatorHandle,
        }
        types {
            #[cfg(feature = "Unity+Collections+AutoFreeAllocator+Try_000000E3_BurstDirectCall")]
            pub Try_000000E3_BurstDirectCall = crate::Unity::Collections::AutoFreeAllocator_Try_000000E3_BurstDirectCall;
            #[cfg(feature = "Unity+Collections+AutoFreeAllocator+Try_000000E3_PostfixBurstDelegate")]
            pub Try_000000E3_PostfixBurstDelegate = crate::Unity::Collections::AutoFreeAllocator_Try_000000E3_PostfixBurstDelegate;
        }
        methods {
            inst fn Dispose();
            inst fn FreeAll();
            inst fn Initialize(backingAllocatorHandle: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
            static fn Try_BurstManaged(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try$BurstManaged";
            inst fn Try_ByRefMut0(block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try";
            static fn Try_IntPtr_ByRefMut1(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32 = "Try";
            inst fn Update();
            inst fn get_Function() -> __il::Gc<crate::Unity::Collections::AllocatorManager_TryFunction>;
            inst fn get_Handle() -> crate::Unity::Collections::AllocatorManager_AllocatorHandle;
            inst fn get_IsAutoDispose() -> bool;
            inst fn get_IsCustomAllocator() -> bool;
            inst fn get_ToAllocator() -> crate::Unity::Collections::Allocator;
            inst fn set_Handle(value: crate::Unity::Collections::AllocatorManager_AllocatorHandle);
        }
    }
}
#[cfg(feature = "cordl_class_Unity+Collections+AutoFreeAllocator+Try_000000E3_BurstDirectCall")]
cordl_type! {
    #[il2cpp("Unity.Collections", "AutoFreeAllocator/Try_000000E3$BurstDirectCall", feature = "Unity+Collections+AutoFreeAllocator+Try_000000E3_BurstDirectCall")]
    class AutoFreeAllocator_Try_000000E3_BurstDirectCall: __il::Il2CppObject {
        methods {
            static fn GetFunctionPointer() -> crate::System::IntPtr;
            static fn GetFunctionPointerDiscard(arg0: __il::ByRefMut<crate::System::IntPtr>);
            static fn Invoke(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_Unity+Collections+AutoFreeAllocator+Try_000000E3_PostfixBurstDelegate"
)]
cordl_type! {
    #[il2cpp("Unity.Collections", "AutoFreeAllocator/Try_000000E3$PostfixBurstDelegate", feature = "Unity+Collections+AutoFreeAllocator+Try_000000E3_PostfixBurstDelegate")]
    class AutoFreeAllocator_Try_000000E3_PostfixBurstDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>, arg2: __il::Gc<crate::System::AsyncCallback>, arg3: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(arg0: __il::Gc<crate::System::IAsyncResult>) -> i32;
            virtual(13) fn Invoke(state: crate::System::IntPtr, block: __il::ByRefMut<crate::Unity::Collections::AllocatorManager_Block>) -> i32;
            ctor fn New(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr);
            inst fn _ctor(arg0: __il::Gc<__il::Il2CppObject>, arg1: crate::System::IntPtr) = ".ctor";
        }
    }
}
