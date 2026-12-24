use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+Marshal")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "Marshal", feature = "System+Runtime+InteropServices+Marshal")]
    class Marshal: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Runtime+InteropServices+Marshal+MarshalerInstanceKeyComparer")]
            pub MarshalerInstanceKeyComparer = crate::System::Runtime::InteropServices::Marshal_MarshalerInstanceKeyComparer;
            #[cfg(feature = "System+Runtime+InteropServices+Marshal+SecureStringAllocator")]
            pub SecureStringAllocator = crate::System::Runtime::InteropServices::Marshal_SecureStringAllocator;
        }
        methods {
            static fn AllocCoTaskMem(cb: i32) -> crate::System::IntPtr;
            static fn AllocHGlobal_IntPtr0(cb: crate::System::IntPtr) -> crate::System::IntPtr = "AllocHGlobal";
            static fn AllocHGlobal_i32_1(cb: i32) -> crate::System::IntPtr = "AllocHGlobal";
            static fn BufferToBSTR(ptr: __il::Gc<__il::Il2CppObject>, slen: i32) -> crate::System::IntPtr;
            static fn ClearAnsi(ptr: crate::System::IntPtr);
            static fn ClearBSTR(ptr: crate::System::IntPtr);
            static fn ClearUnicode(ptr: crate::System::IntPtr);
            static fn Copy_Il2CppArray_i32_IntPtr0(source: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, destination: crate::System::IntPtr, length: i32) = "Copy";
            static fn Copy_IntPtr_Il2CppArray_i32_1(source: crate::System::IntPtr, destination: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, length: i32) = "Copy";
            static fn Copy_IntPtr_Il2CppArray_i32_2(source: crate::System::IntPtr, destination: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, startIndex: i32, length: i32) = "Copy";
            static fn Copy_IntPtr_Il2CppArray_i32_3(source: crate::System::IntPtr, destination: __il::Gc<__il::Il2CppArray<i32>>, startIndex: i32, length: i32) = "Copy";
            static fn Copy_IntPtr_Il2CppArray_i32_4(source: crate::System::IntPtr, destination: __il::Gc<__il::Il2CppArray<f32>>, startIndex: i32, length: i32) = "Copy";
            static fn FreeBSTR(ptr: crate::System::IntPtr);
            static fn FreeCoTaskMem(ptr: crate::System::IntPtr);
            static fn FreeHGlobal(hglobal: crate::System::IntPtr);
            static fn GetCustomMarshalerInstance(_cordl_type: __il::Gc<crate::System::Type>, cookie: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Runtime::InteropServices::ICustomMarshaler>;
            static fn GetDelegateForFunctionPointerInternal(ptr: crate::System::IntPtr, t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Delegate>;
            static fn GetDelegateForFunctionPointer_IntPtr1<TDelegate>(ptr: crate::System::IntPtr) -> TDelegate = "GetDelegateForFunctionPointer";
            static fn GetDelegateForFunctionPointer_Type0(ptr: crate::System::IntPtr, t: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Delegate> = "GetDelegateForFunctionPointer";
            static fn GetFunctionPointerForDelegateInternal(d: __il::Gc<crate::System::Delegate>) -> crate::System::IntPtr;
            static fn GetFunctionPointerForDelegate_Delegate0(d: __il::Gc<crate::System::Delegate>) -> crate::System::IntPtr = "GetFunctionPointerForDelegate";
            static fn GetFunctionPointerForDelegate_TDelegate1<TDelegate>(d: TDelegate) -> crate::System::IntPtr = "GetFunctionPointerForDelegate";
            static fn GetHRForException(e: __il::Gc<crate::System::Exception>) -> i32;
            static fn GetLastWin32Error() -> i32;
            static fn IsComObject(o: __il::Gc<__il::Il2CppObject>) -> bool;
            static fn OffsetOf(t: __il::Gc<crate::System::Type>, fieldName: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn PtrToStringAnsi(ptr: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
            static fn PtrToStringUTF8(ptr: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString>;
            static fn PtrToStringUni_IntPtr0(ptr: crate::System::IntPtr) -> __il::Gc<__il::Il2CppString> = "PtrToStringUni";
            static fn PtrToStringUni_i32_1(ptr: crate::System::IntPtr, len: i32) -> __il::Gc<__il::Il2CppString> = "PtrToStringUni";
            static fn PtrToStructure_Il2CppObject0(ptr: crate::System::IntPtr, structure: __il::Gc<__il::Il2CppObject>) = "PtrToStructure";
            static fn PtrToStructure_IntPtr3<T>(ptr: crate::System::IntPtr) -> T = "PtrToStructure";
            static fn PtrToStructure_T2<T>(ptr: crate::System::IntPtr, structure: T) = "PtrToStructure";
            static fn PtrToStructure_Type1(ptr: crate::System::IntPtr, structureType: __il::Gc<crate::System::Type>) -> __il::Gc<__il::Il2CppObject> = "PtrToStructure";
            static fn ReadByte(ptr: crate::System::IntPtr, ofs: i32) -> u8;
            static fn ReadInt16(ptr: crate::System::IntPtr, ofs: i32) -> i16;
            static fn ReadInt32_IntPtr0(ptr: crate::System::IntPtr) -> i32 = "ReadInt32";
            static fn ReadInt32_i32_1(ptr: crate::System::IntPtr, ofs: i32) -> i32 = "ReadInt32";
            static fn SecureStringGlobalAllocator(len: i32) -> crate::System::IntPtr;
            static fn SecureStringToBSTR(s: __il::Gc<crate::System::Security::SecureString>) -> crate::System::IntPtr;
            static fn SecureStringToGlobalAllocUnicode(s: __il::Gc<crate::System::Security::SecureString>) -> crate::System::IntPtr;
            static fn SecureStringToUnicode(s: __il::Gc<crate::System::Security::SecureString>, allocator: __il::Gc<crate::System::Runtime::InteropServices::Marshal_SecureStringAllocator>) -> crate::System::IntPtr;
            static fn SizeOf_2<T>() -> i32 = "SizeOf";
            static fn SizeOf_Il2CppObject0(structure: __il::Gc<__il::Il2CppObject>) -> i32 = "SizeOf";
            static fn SizeOf_T3<T>(structure: T) -> i32 = "SizeOf";
            static fn SizeOf_Type1(t: __il::Gc<crate::System::Type>) -> i32 = "SizeOf";
            static fn StringToCoTaskMemUTF8(s: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr;
            static fn StringToHGlobalAnsi_Il2CppObject_i32_0(s: __il::Gc<__il::Il2CppObject>, length: i32) -> crate::System::IntPtr = "StringToHGlobalAnsi";
            static fn StringToHGlobalAnsi_Il2CppString1(s: __il::Gc<__il::Il2CppString>) -> crate::System::IntPtr = "StringToHGlobalAnsi";
            static fn StructureToPtr_Il2CppObject0(structure: __il::Gc<__il::Il2CppObject>, ptr: crate::System::IntPtr, fDeleteOld: bool) = "StructureToPtr";
            static fn StructureToPtr_T1<T>(structure: T, ptr: crate::System::IntPtr, fDeleteOld: bool) = "StructureToPtr";
            static fn UnsafeAddrOfPinnedArrayElement_Array0(arr: __il::Gc<crate::System::Array>, index: i32) -> crate::System::IntPtr = "UnsafeAddrOfPinnedArrayElement";
            static fn UnsafeAddrOfPinnedArrayElement_Il2CppArray1<T>(arr: __il::Gc<__il::Il2CppArray<T>>, index: i32) -> crate::System::IntPtr = "UnsafeAddrOfPinnedArrayElement";
            static fn WriteByte(ptr: crate::System::IntPtr, ofs: i32, val: u8);
            static fn WriteInt16(ptr: crate::System::IntPtr, ofs: i32, val: i16);
            static fn ZeroFreeBSTR(s: crate::System::IntPtr);
            static fn ZeroFreeGlobalAllocAnsi(s: crate::System::IntPtr);
            static fn ZeroFreeGlobalAllocUnicode(s: crate::System::IntPtr);
            static fn copy_from_unmanaged(source: crate::System::IntPtr, startIndex: i32, destination: __il::Gc<crate::System::Array>, length: i32);
            static fn copy_from_unmanaged_fixed(source: crate::System::IntPtr, startIndex: i32, destination: __il::Gc<crate::System::Array>, length: i32, fixed_destination_element: __il::Gc<__il::Il2CppObject>);
            static fn copy_to_unmanaged(source: __il::Gc<__il::Il2CppArray<u8>>, startIndex: i32, destination: crate::System::IntPtr, length: i32);
            static fn copy_to_unmanaged_fixed(source: __il::Gc<crate::System::Array>, startIndex: i32, destination: crate::System::IntPtr, length: i32, fixed_source_element: __il::Gc<__il::Il2CppObject>);
            static fn skip_fixed(array: __il::Gc<crate::System::Array>, startIndex: i32) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+Marshal+MarshalerInstanceKeyComparer")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "Marshal/MarshalerInstanceKeyComparer", feature = "System+Runtime+InteropServices+Marshal+MarshalerInstanceKeyComparer")]
    class Marshal_MarshalerInstanceKeyComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<crate::System::ValueTuple_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn Equals(lhs: crate::System::ValueTuple_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppString>>, rhs: crate::System::ValueTuple_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppString>>) -> bool;
            inst fn GetHashCode(key: crate::System::ValueTuple_2<__il::Gc<crate::System::Type>, __il::Gc<__il::Il2CppString>>) -> i32;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Runtime+InteropServices+Marshal+SecureStringAllocator")]
cordl_type! {
    #[il2cpp("System.Runtime.InteropServices", "Marshal/SecureStringAllocator", feature = "System+Runtime+InteropServices+Marshal+SecureStringAllocator")]
    class Marshal_SecureStringAllocator: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(len: i32) -> crate::System::IntPtr;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
