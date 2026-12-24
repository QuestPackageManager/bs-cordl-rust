use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextAsset")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextAsset", feature = "UnityEngine+TextAsset")]
    class TextAsset: crate::UnityEngine::Object, marker = UnityObject {
        types {
            #[cfg(feature = "UnityEngine+TextAsset+CreateOptions")]
            pub CreateOptions = crate::UnityEngine::TextAsset_CreateOptions;
            #[cfg(feature = "UnityEngine+TextAsset+EncodingUtility")]
            pub EncodingUtility = crate::UnityEngine::TextAsset_EncodingUtility;
        }
        methods {
            static fn DecodeString(bytes: __il::Gc<__il::Il2CppArray<u8>>) -> __il::Gc<__il::Il2CppString>;
            inst fn GetData<T>() -> crate::Unity::Collections::NativeArray_1<T>;
            inst fn GetDataPtr() -> crate::System::IntPtr;
            static fn GetDataPtr_Injected(_unity_self: crate::System::IntPtr) -> crate::System::IntPtr;
            inst fn GetDataSize() -> i64;
            static fn GetDataSize_Injected(_unity_self: crate::System::IntPtr) -> i64;
            inst fn GetPreview(maxChars: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn GetPreviewBytes(maxByteCount: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn GetPreviewBytes_Injected(_unity_self: crate::System::IntPtr, maxByteCount: i32) -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn Internal_CreateInstance(_cordl_self: __il::Gc<crate::UnityEngine::TextAsset>, text: __il::Gc<__il::Il2CppString>);
            static fn Internal_CreateInstanceFromBytes(_cordl_self: __il::Gc<crate::UnityEngine::TextAsset>, bytes: crate::System::ReadOnlySpan_1<u8>);
            static fn Internal_CreateInstanceFromBytes_Injected(_cordl_self: __il::Gc<crate::UnityEngine::TextAsset>, bytes: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn Internal_CreateInstance_Injected(_cordl_self: __il::Gc<crate::UnityEngine::TextAsset>, text: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            ctor fn New_0();
            ctor fn New_Il2CppString1(text: __il::Gc<__il::Il2CppString>);
            ctor fn New_ReadOnlySpan_1_2(bytes: crate::System::ReadOnlySpan_1<u8>);
            ctor fn New_TextAsset_CreateOptions_Il2CppString3(options: crate::UnityEngine::TextAsset_CreateOptions, text: __il::Gc<__il::Il2CppString>);
            ctor fn New_TextAsset_CreateOptions_ReadOnlySpan_1_4(options: crate::UnityEngine::TextAsset_CreateOptions, bytes: crate::System::ReadOnlySpan_1<u8>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_ReadOnlySpan_1_2(bytes: crate::System::ReadOnlySpan_1<u8>) = ".ctor";
            inst fn _ctor_TextAsset_CreateOptions_Il2CppString3(options: crate::UnityEngine::TextAsset_CreateOptions, text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_TextAsset_CreateOptions_ReadOnlySpan_1_4(options: crate::UnityEngine::TextAsset_CreateOptions, bytes: crate::System::ReadOnlySpan_1<u8>) = ".ctor";
            inst fn get_bytes() -> __il::Gc<__il::Il2CppArray<u8>>;
            static fn get_bytes_Injected(_unity_self: crate::System::IntPtr) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn get_dataSize() -> i64;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextAsset+CreateOptions")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextAsset/CreateOptions")]
    enum TextAsset_CreateOptions: i32 {
        CreateNativeObject = 1i32,
        None = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextAsset+EncodingUtility")]
cordl_type! {
    #[il2cpp("UnityEngine", "TextAsset/EncodingUtility", feature = "UnityEngine+TextAsset+EncodingUtility")]
    class TextAsset_EncodingUtility: __il::Il2CppObject {}
}
