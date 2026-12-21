use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+GCHandle")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "GCHandle", feature = "System+Runtime+InteropServices+GCHandle")]
    struct GCHandle {
        fields {
            pub handle: crate::System::IntPtr,
        }
        methods {
            inst fn AddrOfPinnedObject() -> crate::System::IntPtr;
            static fn Alloc_GCHandleType1(value: __il::Gc<__il::Il2CppObject>, _cordl_type: crate::System::Runtime::InteropServices::GCHandleType) -> crate::System::Runtime::InteropServices::GCHandle = "Alloc";
            static fn Alloc_Il2CppObject0(value: __il::Gc<__il::Il2CppObject>) -> crate::System::Runtime::InteropServices::GCHandle = "Alloc";
            static fn CanDereferenceHandle(handle: crate::System::IntPtr) -> bool;
            static fn CheckCurrentDomain(handle: crate::System::IntPtr) -> bool;
            virtual(0) fn Equals(o: __il::Gc<__il::Il2CppObject>) -> bool;
            inst fn Free();
            static fn FreeHandle(handle: crate::System::IntPtr);
            static fn FromIntPtr(value: crate::System::IntPtr) -> crate::System::Runtime::InteropServices::GCHandle;
            static fn GetAddrOfPinnedObject(handle: crate::System::IntPtr) -> crate::System::IntPtr;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetRef(handle: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject>;
            static fn GetTarget(handle: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject>;
            static fn GetTargetHandle(obj: __il::Gc<__il::Il2CppObject>, handle: crate::System::IntPtr, _cordl_type: crate::System::Runtime::InteropServices::GCHandleType) -> crate::System::IntPtr;
            static fn SetRef(handle: crate::System::IntPtr, value: __il::Gc<__il::Il2CppObject>);
            static fn ToIntPtr(value: crate::System::Runtime::InteropServices::GCHandle) -> crate::System::IntPtr;
            inst fn _ctor_Il2CppObject1(obj: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject_GCHandleType2(value: __il::Gc<__il::Il2CppObject>, _cordl_type: crate::System::Runtime::InteropServices::GCHandleType) = ".ctor";
            inst fn _ctor_IntPtr0(h: crate::System::IntPtr) = ".ctor";
            inst fn get_IsAllocated() -> bool;
            inst fn get_Target() -> __il::Gc<__il::Il2CppObject>;
            static fn op_Equality(a: crate::System::Runtime::InteropServices::GCHandle, b: crate::System::Runtime::InteropServices::GCHandle) -> bool;
            static fn op_Explicit_GCHandle0(value: crate::System::Runtime::InteropServices::GCHandle) -> crate::System::IntPtr = "op_Explicit";
            static fn op_Explicit_IntPtr1(value: crate::System::IntPtr) -> crate::System::Runtime::InteropServices::GCHandle = "op_Explicit";
            inst fn set_Target(value: __il::Gc<__il::Il2CppObject>);
        }
    }
}
