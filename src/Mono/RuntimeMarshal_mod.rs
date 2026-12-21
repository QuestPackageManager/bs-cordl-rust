use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Mono+RuntimeMarshal")]
cordl_type! {
    #[il2cpp("Mono", "RuntimeMarshal", feature = "Mono+RuntimeMarshal")]
    class RuntimeMarshal: __il::Il2CppObject {
        methods {
            static fn AsciHexDigitValue(c: i32) -> i32;
            static fn DecodeBlobArray(ptr: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn DecodeBlobSize(in_ptr: crate::System::IntPtr, out_ptr: __il::ByRefMut<crate::System::IntPtr>) -> i32;
            static fn FreeAssemblyName(name: __il::ByRefMut<crate::Mono::MonoAssemblyName>, freeStruct: bool);
            static fn MarshalString(str: __il::Gc<__il::Il2CppString>) -> crate::Mono::SafeStringMarshal;
            static fn PtrToUtf8String(ptr: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
