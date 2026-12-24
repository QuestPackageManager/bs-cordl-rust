use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+ICustomMarshaler")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "ICustomMarshaler", feature = "System+Runtime+InteropServices+ICustomMarshaler")]
    interface ICustomMarshaler, contract = ICustomMarshaler_Methods {
        methods {
            virtual(3) fn CleanUpManagedData(ManagedObj: __il::Gc<__il::Il2CppObject>);
            virtual(2) fn CleanUpNativeData(pNativeData: crate::System::IntPtr);
            virtual(4) fn GetNativeDataSize() -> i32;
            virtual(1) fn MarshalManagedToNative(ManagedObj: __il::Gc<__il::Il2CppObject>) -> crate::System::IntPtr;
            virtual(0) fn MarshalNativeToManaged(pNativeData: crate::System::IntPtr) -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
